# Proof of the even binomial moment conjecture of Brent, Ohtsuka, Osborn and Prodinger

Haobo Ma and Wenlin Zhang, 15 December 2026. [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

## Build

The bibliography is part of `note.tex`. Run `tectonic note.tex` with Tectonic 0.17.0, or run `pdflatex note.tex` twice with Latin Modern and the AMS packages installed.

## Mathematical scope

[BrentEvenMomentPolynomial.result](https://github.com/the-omega-institute/trureturing/blob/c0eb937746671cf18f206d994a4277e8d3ba0e68/D5/S3/ArithSums/BrentEvenMomentPolynomial.lean#L468) proves that for each nonnegative r there is an integer polynomial P satisfying 2^(4n) P(n) = 2^r W_{2r}(n) for every nonnegative n. Theorem 1 gives a written proof for mixed exponents, with the sharp denominator, leading coefficient and full reduction modulo two. Corollaries 2 and 3 determine coefficient gcds and the exact power of two in Q_b(2X). Corollary 4 gives the minimal recurrence and reduced generating-function denominator for every even moment sequence. Its r=1,2 cases recover the formulas of Colin Barker dated 11 February 2016 in OEIS A268148 and A268152; r=3 recovers A269877, introduced by Vincenzo Librandi on 10 May 2016.

## Exact finite comparisons

With Rust 2021 or later, run

```sh
rustc --edition 2021 -C overflow-checks=yes check.rs -o check
./check
```

The program uses signed 128-bit integer arithmetic. It counts even set partitions by the block containing the first position. Multiplying the two counting polynomials gives the counts in equation (2). It expands equation (3) and compares its values after clearing denominators with 594 original binomial sums: every nonnegative pair with a+b at most 10, and n from 0 through 8. Overflow checks are enabled.

It checks degree, leading coefficient, both parity formulas and integer-value parity for all 66 polynomials, and primitivity for the 45 positive pairs. Independently, Brent's recurrence (6) in Generalizing Tuenter’s Binomial Sums generates the single-moment polynomials Q. The program checks equation (1) and its coefficient gcd for r from 0 through 5, and Corollary 3 for b from 0 through 10. For r from 0 through 5, it checks the vanishing differences of order 2r+1 at n=0,1,2,3, the nonzero top difference at n=0, and the degree bound for the generating-function numerator. It also checks the exact numerators in A268148, A268152 and A269877. These finite comparisons supplement the all-parameter written proofs.

The SHA-256 of the standard output, with LF line endings, is `37302c948025eb54d36155c5a717db7ac169eab54f9eb4de386bbb4db2d75a28`.
