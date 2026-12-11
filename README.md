# The Art of Computer Systems Performance Analysis

Original study notes for Raj Jain’s *The Art of Computer Systems Performance Analysis: Techniques for Experimental Design, Measurement, Simulation, and Modeling* ([Wiley, 1991](https://www.wiley.com/en-ie/the-art-of-computer-systems-performance-analysis-techniques-for-experimental-design-measurement-simulation-and-modeling-p-9780471503361), ISBN 978-0-471-50336-1). The guide tracks all 36 chapters in the original edition and corrects the numbering drift in the author's abridged web index.

- [Start here](start.md) for the two paired Python and Rust labs.
- [Chapter index](CHAPTERS.md) for files in edition order.
- Intended Pages URL: [textbook reader](https://reverse-distill-computer-textbooks.github.io/the_art_of_computer_systems_performance_analysis/). This private commit does not enable a deployment. The local reader uses pinned CDN versions of its Markdown renderer, sanitizer, and highlighter.

## Run locally

```sh
python3 -m http.server 8000
# Open http://localhost:8000/ in your browser.
```

From the repository root, with Python 3.10+ and stable Rust:

```sh
python3 -m unittest discover -s tests -v
for lab in factorial batch_means; do
  python3 "examples/$lab.py"
  rustc --edition=2021 "examples/$lab.rs" -o "/tmp/$lab"
  "/tmp/$lab"
  rustc --edition=2021 --test "examples/$lab.rs" -o "/tmp/test-$lab"
  "/tmp/test-$lab"
done
```

The labs require only standard libraries. The license covers this companion's original material, not Jain’s book.
