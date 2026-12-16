// Exact finite comparisons for the mixed binomial moments. No external crates.
type Poly = Vec<i128>; // constant coefficient first

fn choose(n: usize, k: usize) -> i128 {
    (1..=k).fold(1, |v, j| v * (n + 1 - j) as i128 / j as i128)
}
fn add(p: &mut Poly, q: &Poly, k: i128) {
    if p.len() < q.len() {
        p.resize(q.len(), 0)
    }
    for (x, y) in p.iter_mut().zip(q) {
        *x += k * y;
    }
}
fn mul(p: &Poly, q: &Poly) -> Poly {
    let mut r = vec![0; p.len() + q.len() - 1];
    for (i, x) in p.iter().enumerate() {
        for (j, y) in q.iter().enumerate() {
            r[i + j] += x * y;
        }
    }
    r
}
fn eval(p: &Poly, n: i128) -> i128 {
    p.iter().rev().fold(0, |v, x| v * n + x)
}
// Count partitions into even blocks by choosing the block of the first position.
fn counts(k: usize) -> Poly {
    if k == 0 {
        return vec![1];
    }
    let mut c = vec![0; k + 1];
    for j in 1..=k {
        for (i, x) in counts(k - j).iter().enumerate() {
            c[i + 1] += choose(2 * k - 1, 2 * j - 1) * x;
        }
    }
    c
}
fn polynomial(a: usize, b: usize) -> Poly {
    let mut k = vec![1];
    let mut p = vec![];
    for (m, x) in mul(&counts(a), &counts(b)).into_iter().enumerate() {
        add(&mut p, &k, x * (1i128 << ((a + b) / 2 - m / 2)));
        let j = m as i128;
        k = mul(
            &k,
            &if m % 2 == 0 {
                vec![-(j / 2), 1]
            } else {
                vec![-j, 2]
            },
        );
    }
    p
}
fn original(a: usize, b: usize, n: usize) -> i128 {
    let mut sum = 0;
    for u in 0..=2 * n {
        for v in 0..=2 * n {
            let i = u as i128 - n as i128;
            let j = v as i128 - n as i128;
            let weight = choose(2 * n, u) * choose(2 * n, v);
            let term = if a == b {
                (i * i - j * j).abs().pow((2 * a) as u32)
            } else {
                (i + j).pow((2 * a) as u32) * (i - j).pow((2 * b) as u32)
            };
            sum += weight * term;
        }
    }
    sum
}
// Independently form Tuenter's Q polynomials via Brent (2015), equation (6).
fn next_q(p: &Poly) -> Poly {
    let mut shifted = vec![0];
    for &c in p.iter().rev() {
        shifted = mul(&shifted, &vec![-1, 1]);
        shifted[0] += c;
    }
    shifted.pop();
    let mut q = mul(p, &vec![0, 0, 2]);
    add(&mut q, &mul(&shifted, &vec![0, 1, -2]), 1);
    assert_eq!(q.pop(), Some(0));
    q
}
fn gcd(mut x: i128, mut y: i128) -> i128 {
    while y != 0 {
        (x, y) = (y, x % y);
    }
    x.abs()
}
fn main() {
    let mut q = vec![vec![1]];
    let mut checks = 0;
    for s in 0..=10 {
        if s > 0 {
            q.push(next_q(&q[s - 1]));
        }
        let h = s / 2;
        for a in 0..=s {
            let b = s - a;
            let p = polynomial(a, b);
            assert_eq!(p.len(), s + 1);
            assert_ne!(p[s], 0);
            let reduced: Poly = p.iter().map(|c| c & 1).collect();
            assert_eq!(reduced.iter().rposition(|&x| x == 1), Some(s - h));
            let mut falling = (0..h).fold(vec![1], |v, j| mul(&v, &vec![-(j as i128), 1]));
            if s % 2 == 1 {
                falling = mul(&falling, &vec![0, 1]);
            }
            for i in 0..=s {
                assert_eq!(reduced[i], falling.get(i).unwrap_or(&0) & 1);
            }
            let pairings = |k: usize| (1..=k).map(|j| (2 * j - 1) as i128).product::<i128>();
            assert_eq!(p[s], (1i128 << h) * pairings(a) * pairings(b));
            for n in 0..=8 {
                let parity = if s == 0 {1} else if s < 4 {n % 2} else {0};
                assert_eq!(eval(&p,n as i128) & 1,parity as i128);
            }
            for n in 0..=8 {
                assert_eq!(
                    eval(&p, n as i128) * (1i128 << (4 * n)),
                    original(a, b, n) * (1i128 << h),
                    "a={a}, b={b}, n={n}"
                );
                checks += 1;
            }
            if a > 0 && b > 0 {
                assert_eq!(p.iter().copied().fold(0, gcd), 1);
            }
            if a == 0 {
                let scaled: Poly = q[b]
                    .iter()
                    .enumerate()
                    .map(|(i, x)| x * (1i128 << i))
                    .collect();
                assert_eq!(
                    scaled,
                    p.iter().map(|x| x * (1i128 << (b - h))).collect::<Poly>()
                );
                assert_eq!(
                    scaled.into_iter().fold(0, gcd).trailing_zeros(),
                    (b - h) as u32
                );
            }
            if a == b {
                let mut conv = vec![];
                for k in 0..=s {
                    add(
                        &mut conv,
                        &mul(&q[k], &q[s - k]),
                        (-1i128).pow(k as u32) * choose(s, k),
                    );
                }
                assert_eq!(conv, p.iter().map(|x| x * (1i128 << a)).collect::<Poly>());
                assert_eq!(conv.into_iter().fold(0, gcd), 1i128 << a);
                let order = s + 1;
                for n in 0..=3 {
                    let difference: i128 = (0..=order).map(|j| {
                        (-1i128).pow((order-j) as u32) * choose(order,j) * eval(&p,(n+j) as i128)
                    }).sum();
                    assert_eq!(difference,0);
                }
                let top_difference: i128 = (0..=s).map(|j| {
                    (-1i128).pow((s-j) as u32) * choose(s,j) * eval(&p,j as i128)
                }).sum();
                assert_eq!(top_difference,(1..=s).map(|j| j as i128).product::<i128>() * p[s]);
                assert_ne!(top_difference,0);
                let numerator: Poly = (0..=order).map(|k| (0..=k).map(|j| {
                    choose(order,j) * (-16i128).pow(j as u32) * 16i128.pow((k-j) as u32)
                        * eval(&p,(k-j) as i128) / (1i128 << a)
                }).sum()).collect();
                assert_eq!(numerator[order],0);
                if a == 1 { assert_eq!(numerator,vec![0,8,384,0]); }
                if a == 2 { assert_eq!(numerator,vec![0,8,8192,542720,3342336,0]); }
                if a == 3 { assert_eq!(numerator,vec![0,8,8*15104,8*7953024,8*585181184,8*8538456064,8*19750453248,0]); }
                if a <= 3 { println!("P_{{{a},{a}}} in ascending degree = {p:?}"); }
            }
        }
    }
    assert_eq!(checks, 594);
    println!("594 binomial sums agree for a,b >= 0, a+b <= 10, 0 <= n <= 8.");
    println!("Degree, leading coefficient and full mod-two formula agree for all 66 polynomials.");
    println!("Coefficient gcd is one for all 45 positive pairs.");
    println!("Q_b(2X) has the predicted power of two for 0 <= b <= 10.");
    println!("Convolutions and coefficient gcds agree for 0 <= r <= 5.");
    println!("Recurrences, nonzero top differences and generating-function degrees agree for 0 <= r <= 5.");
    println!("Generating-function numerators agree with A268148, A268152 and A269877.");
}
