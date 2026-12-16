# Proof of the even binomial moment conjecture of Brent, Ohtsuka, Osborn and Prodinger

**Authors:** Haobo Ma, Wenlin Zhang

By pairing two random walks, we prove the conjecture of Brent, Ohtsuka, Osborn and Prodinger (Journal of Integer Sequences 19, Article 16.3.7, Section 3.3, p. 10, after Theorem 9) that for every nonnegative integer r, the normalized double binomial moment 2^(r-4n) W_{2r}(n) is a polynomial in n with integer coefficients. Its reduction modulo two is X(X-1)...(X-r+1), so the exponent r is optimal. For unequal even powers of the two factors of the difference of squares, we determine the exact denominator and the full reduction modulo two. The same polynomial description gives the minimal linear recurrence for each even moment sequence.

- PDF: [frozen public file](paper.pdf)
- DOI: [https://doi.org/10.5281/zenodo.25246850](https://doi.org/10.5281/zenodo.25246850)
- Concept DOI: [https://doi.org/10.5281/zenodo.25246849](https://doi.org/10.5281/zenodo.25246849)
- License: CC-BY-4.0
- Version: 2
- Mathesis record: [brent-ohtsuka-osborn-prodinger-even-moment-integrality](https://mathesis-omega-research.apps.chrono-ai.fun/papers/brent-ohtsuka-osborn-prodinger-even-moment-integrality?version=2)

## How to cite

Haobo Ma, Wenlin Zhang (2026). Proof of the even binomial moment conjecture of Brent, Ohtsuka, Osborn and Prodinger. Mathesis, version 2. https://doi.org/10.5281/zenodo.25246850

## Statement progress

| Statement | Formalization status | Source | Verification basis |
|---|---|---|---|
| Theorem (s1) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/c0eb937746671cf18f206d994a4277e8d3ba0e68/D5/S3/ArithSums/BrentEvenMomentPolynomial.lean) | No public receipt |
| Corollary (s2) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/c0eb937746671cf18f206d994a4277e8d3ba0e68/D5/S3/ArithSums/BrentEvenMomentPolynomial.lean) | No public receipt |
| Corollary (s3) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/c0eb937746671cf18f206d994a4277e8d3ba0e68/D5/S3/ArithSums/BrentEvenMomentPolynomial.lean) | No public receipt |
| Corollary (s4) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/c0eb937746671cf18f206d994a4277e8d3ba0e68/D5/S3/ArithSums/BrentEvenMomentPolynomial.lean) | No public receipt |

## Prove a result from this paper

For a ready paper-owned target, read its statement, mathematical value and source in `lean/targets.json`, then the exact proposition in `lean/targets/TARGET_ID/Target.lean`. In GitHub's browser editor, edit `lean/proofs/TARGET_ID/Solution.lean` and optional helpers under `lean/proofs/TARGET_ID/Modules/`, then open one target per pull request. Read the **Mathesis paper proof** check on that revision. This route needs no local Rust or Lean build, NyxID API token or shared-request registration. See [CONTRIBUTING.md](CONTRIBUTING.md) for the proof declaration, optional local setup and other contribution routes.

Mathesis aggregates paper targets and existing shared requests in one task pool and leaderboard, preserving original proof evidence and existing credit eligibility. Original paper authors and proof contributors remain separate; `formalization/nodes.json` retains the projected statement evidence and attribution. If this repository has no ready paper-owned target, follow the target's linked action in the Mathesis task pool.
