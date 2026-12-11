//! Balanced two-level factorial analysis by an in-place Walsh-Hadamard transform.
#[derive(Debug)]
pub struct Fit {
    pub contrast_sums: Vec<i128>,
    pub observation_count: usize,
    pub sse_numerator: i128,
    pub repeats: usize,
}

impl Fit {
    pub fn coefficient(&self, mask: usize) -> f64 {
        self.contrast_sums[mask] as f64 / self.observation_count as f64
    }
    pub fn sse(&self) -> f64 { self.sse_numerator as f64 / self.repeats as f64 }
    pub fn residual_df(&self) -> usize {
        self.observation_count - self.contrast_sums.len()
    }
}

pub fn fit(cells: &[Vec<i64>]) -> Result<Fit, &'static str> {
    let m = cells.len();
    if !(2..=4096).contains(&m) || !m.is_power_of_two() {
        return Err("need 2^k cells for 1 <= k <= 12");
    }
    let r = cells[0].len();
    if !(1..=4096).contains(&r) || cells.iter().any(|v| v.len() != r) {
        return Err("need the same 1–4096 replicates in all cells");
    }
    let mut sums = Vec::with_capacity(m);
    let mut sse = 0i128;
    for cell in cells {
        let (mut sum, mut squares) = (0i128, 0i128);
        for &x in cell {
            if !(-1_000_000_000..=1_000_000_000).contains(&x) {
                return Err("use integer measurements in [-10^9, 10^9]");
            }
            let y = i128::from(x);
            sum += y;
            squares += y*y;
        }
        sums.push(sum);
        sse += r as i128 * squares - sum*sum;
    }
    let mut stride = 1;
    while stride < m {
        for block in (0..m).step_by(2*stride) {
            for i in block..block+stride {
                let (a,b) = (sums[i],sums[i+stride]);
                sums[i] = a+b;
                sums[i+stride] = a-b;
            }
        }
        stride *= 2;
    }
    Ok(Fit { contrast_sums: sums, observation_count: m*r, sse_numerator: sse, repeats: r })
}

fn main() {
    let f = fit(&[vec![92,94],vec![108,110],vec![98,100],vec![102,104]]).unwrap();
    for (i,s) in ["intercept","cache","prefetch","interaction"].iter().enumerate() {
        println!("{s}: coefficient {:.2}", f.coefficient(i));
    }
    println!("pure error SSE: {:.2}; df: {}", f.sse(), f.residual_df());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exhaustive_small_designs() {
        for encoded in 0..3i64.pow(8) {
            for r in 1..=3 {
                let cells: Vec<Vec<i64>> = (0..8).map(|i| {
                    let a = (encoded / 3i64.pow(i)) % 3 - 1;
                    (0..r).map(|j| a+2*j).collect()
                }).collect();
                let f = fit(&cells).unwrap();
                let (mut pair_sum, mut counts) = (0, vec![0;8]);
                for (i, xs) in cells.iter().enumerate() {
                    for (k, a) in xs.iter().enumerate() {
                        for b in &xs[..k] { pair_sum += i128::from((a-b)*(a-b)); }
                        for (mask, c) in counts.iter_mut().enumerate() {
                            if (mask & i).count_ones() % 2 == 0 { *c += i128::from(*a); }
                            else { *c -= i128::from(*a); }
                        }
                    }
                }
                assert_eq!(f.contrast_sums, counts);
                assert_eq!(f.sse_numerator, pair_sum);
                assert_eq!(f.residual_df(),8*(r-1) as usize);
            }
        }
    }

    #[test]
    fn fixture_and_validation() {
        let f = fit(&[vec![92,94],vec![108,110],vec![98,100],vec![102,104]]).unwrap();
        assert_eq!((0..4).map(|i| f.coefficient(i)).collect::<Vec<_>>(), vec![101.0,-5.0,0.0,-3.0]);
        assert_eq!((f.sse(),f.residual_df()),(8.0,4));
        assert!(fit(&[]).is_err());
        assert!(fit(&[vec![],vec![]]).is_err());
        assert!(fit(&[vec![1],vec![2,3]]).is_err());
        assert!(fit(&[vec![1_000_000_001],vec![0]]).is_err());
    }
}
