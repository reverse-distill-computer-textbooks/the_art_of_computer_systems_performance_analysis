//! Compare IID and nonoverlapping batch-means standard-error estimates.
#[derive(Debug)]
pub struct Summary {
    pub mean: f64,
    pub iid_se: f64,
    pub batch_se: f64,
    pub batch_count: usize,
}

fn mean(xs: &[f64]) -> f64 { xs.iter().sum::<f64>() / xs.len() as f64 }

fn se(xs: &[f64]) -> f64 {
    let center = mean(xs);
    let n = xs.len() as f64;
    (xs.iter().map(|x| (x - center) * (x - center)).sum::<f64>() / (n * (n - 1.0))).sqrt()
}

/// Require at least two equal batches. The result has no guaranteed coverage.
pub fn summarize(series: &[f64], batch: usize) -> Result<Summary, &'static str> {
    let n = series.len();
    if batch < 1 || n / batch < 2 || n % batch != 0 {
        return Err("batch must divide the sample and leave at least two groups");
    }
    if series.iter().any(|x| !x.is_finite()) { return Err("observations must be finite"); }
    let means = series.chunks_exact(batch).map(mean).collect::<Vec<_>>();
    let s = Summary { mean: mean(series), iid_se: se(series), batch_se: se(&means), batch_count: means.len() };
    if [s.mean, s.iid_se, s.batch_se].iter().any(|x| !x.is_finite()) {
        return Err("arithmetic overflow; rescale the observations");
    }
    Ok(s)
}

fn main() {
    // Deliberate persistence within each run, not a coverage experiment.
    let series = [8.0,12.0,10.0,14.0].iter().flat_map(|&x| [x; 4]).collect::<Vec<_>>();
    println!("size count  mean     iid_se batch_se");
    for batch in [1,2,4,8] {
        let s = summarize(&series, batch).unwrap();
        println!("{batch:4} {:5} {:5.2} {:10.6} {:8.6}", s.batch_count,s.mean,s.iid_se,s.batch_se);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn close(a: f64, b: f64) { assert!((a - b).abs() < 1e-12, "{a} != {b}"); }

    fn pairwise_se_squared(xs: &[f64]) -> f64 {
        let mut pairs = 0.0;
        for (i, &x) in xs.iter().enumerate() {
            for &y in &xs[i+1..] { pairs += (x-y).powi(2); }
        }
        let n = xs.len() as f64;
        pairs / (n*n*(n-1.0))
    }

    #[test]
    fn hand_fixture() {
        let s = summarize(&[1.,1.,3.,3.], 2).unwrap();
        close(s.mean,2.0);
        close(s.iid_se.powi(2),1.0/3.0);
        close(s.batch_se.powi(2),1.0);
        assert_eq!(s.batch_count,2);
    }

    #[test]
    fn independent_pairwise_reference() {
        for mut code in 0..729 {
            let mut xs = [0.0; 6];
            for x in &mut xs { *x = (code % 3) as f64 - 1.0; code /= 3; }
            for batch in [1,2,3] {
                let s = summarize(&xs,batch).unwrap();
                let means = (0..6/batch).map(|i| {
                    (0..batch).map(|j| xs[i*batch+j] / batch as f64).sum()
                }).collect::<Vec<_>>();
                close(s.iid_se.powi(2), pairwise_se_squared(&xs));
                close(s.batch_se.powi(2), pairwise_se_squared(&means));
                close(s.mean,means.iter().sum::<f64>() / means.len() as f64);
            }
        }
    }

    #[test]
    fn invalid_inputs() {
        for batch in [0,3,4] { assert!(summarize(&[1.,1.,3.,3.],batch).is_err()); }
        assert!(summarize(&[f64::NAN,0.0],1).is_err());
        assert!(summarize(&[f64::MAX,-f64::MAX],1).is_err());
    }
}
