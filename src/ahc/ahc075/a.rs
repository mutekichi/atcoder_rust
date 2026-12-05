#![allow(unused_imports)]
#![allow(unused_macros)]
#![allow(dead_code)]
#![allow(non_snake_case)]

use itertools::{Itertools, iproduct};
use memoise::memoise;
use num_integer::gcd;
use proconio::input;
use proconio::marker::{Bytes, Chars, Usize1};
use rand::{prelude::*, random_range};
use std::cmp::{Ordering, Reverse, max, min};
use std::collections::btree_map::Entry;
use std::collections::{
    BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque,
};
use std::io::{BufWriter, Write, stdout};
use std::mem::swap;
use std::ops::Bound::{self, Excluded, Included, Unbounded};
use std::time::Instant;

const N: usize = 60;
const CAP_KETA: usize = 20;
const TRIAL_KETA: usize = 13;

const TIME_1: u128 = 800;
const TIME_2: u128 = 1000;

#[allow(unused_variables)]
fn main() {
    let mut rng = rand::rng();
    input! {
        _: usize, s: usize,
    }
    let start_time = Instant::now();
    let mut best_diff = INF_ISIZE;
    let mut A = vec![];
    let mut k = 0;

    let mut count = 0;
    while start_time.elapsed().as_millis() < TIME_1 {
        let (temp_A, temp_k) = make_A_k(s, &mut rng);
        let diff = solve(&temp_A, temp_k) as isize - s as isize;
        if diff.abs() < best_diff.abs() {
            A = temp_A.clone();
            k = temp_k.clone();
            best_diff = diff;
        }
        count += 1;
    }

    eprintln!("TRIALS: {}", count);
    eprintln!("TARGET: {:060b}", s);
    eprintln!("MYBEST: {:060b}", solve(&A, k));

    k = k << 1;
    for i in 0..N {
        A[i] = A[i] << 1;
    }

    count = 0;
    loop {
        let elapsed = start_time.elapsed().as_millis();
        if elapsed > TIME_2 {
            break;
        }
        let temp_A = make_A_k_2(&mut rng, &A, best_diff, k);
        let diff = solve(&temp_A, k) as isize - s as isize;
        if diff.abs() < best_diff.abs() {
            eprintln!("UPDATED");
            A = temp_A.clone();
            k = k << 1;
            for i in 0..N {
                A[i] = A[i] << 1;
            }
            best_diff = diff;
        }
        count += 1;
        // let new_score = solve(&new_A, k);
    }
    eprintln!();
    eprintln!("TRIALS: {}", count);
    eprintln!("TARGET: {:060b}", s);
    eprintln!("MYBEST: {:060b}", solve(&A, k));

    /*
    let mut prev_score = best_score;
    let mut START_TEMP = 50.0;
    let mut END_TEMP = 10.0;
    let mut TEMP_DIFF = START_TEMP - END_TEMP;
    let start_time = Instant::now();
    let timelimit_2_f = TIME_2 as f64;
    loop {
        let elapsed = start_time.elapsed().as_millis();
        if elapsed > TIME_2 {
            break;
        }
        let new_A = vec![];
        // modify A

        let new_score = solve(&new_A, k);
        let temp = START_TEMP + TEMP_DIFF * elapsed as f64 / timelimit_2_f;
        let prob = ((new_score - prev_score) as f64 / temp).exp();
    }
    */

    println!("{}", k);
    println!("{}", A.iter().join(" "));
}
fn make_A_k_2(
    rng: &mut ThreadRng,
    A: &Vec<usize>,
    diff: isize,
    k: usize,
) -> Vec<usize> {
    let mut new_A = Vec::with_capacity(N);
    let p = (0.5 + diff as f64 / (k << 34) as f64).clamp(0.2, 0.8);

    eprintln!("{}", p);
    for i in 0..N {
        new_A.push(if rng.random_bool(p) {
            A[i] + 1
        } else {
            A[i] - 1
        });
    }
    new_A
}

fn make_A_k(
    s: usize,
    rng: &mut ThreadRng,
) -> (Vec<usize>, usize) {
    let s_upper = s >> (N - 9);
    let range_max = 41;
    let range_min = 20;
    let default_range =
        range_min + (range_max - range_min) * s_upper / (1 << 9);

    let k = 1 << TRIAL_KETA;
    let mut A = Vec::with_capacity(N);
    let divisor = rng.random_range(default_range - 3..=default_range + 3);
    let variance = default_range * default_range * 20;
    for i in 0..N {
        A.push(k / divisor + rng.random_range(..=(60 + i) * k / variance));
    }
    A.sort_unstable();
    (A, k)
}

// fn make_A_k() -> (Vec<usize>, usize) {
//     let k = 1 << 19;
//     let mut A = vec![];
//     for _ in 0..2 {
//         A.push(k + 1);
//     }
//     for _ in 0..N - 2 {
//         A.push(1);
//     }
//     (A, k)
// }

fn solve(
    A: &Vec<usize>,
    k: usize,
) -> usize {
    let mut dp = vec![vec![0; k + 1]; N + 1];
    dp[0][0] = 1;
    for i in 0..N {
        for j in 0..=k {
            dp[i + 1][j] = dp[i][j];
            if j >= A[i] {
                dp[i + 1][j] += dp[i][j - A[i]];
            }
        }
    }
    dp[N].iter().sum::<usize>()
}

const INF_I64: i64 = 1 << 60;
const INF_U64: u64 = 1 << 60;
const INF_USIZE: usize = 1 << 60;
const INF_ISIZE: isize = 1 << 60;
const INF_F64: f64 = 1e18;
const INF_I128: i128 = 1 << 120;
const DIR4: [(isize, isize); 4] = [(0, 1), (0, -1), (1, 0), (-1, 0)];
#[rustfmt::skip]
const DIR8: [(isize, isize); 8] = [(0, 1), (0, -1), (1, 0), (-1, 0), (1, 1), (1, -1), (-1, 1), (-1, -1)];
const C998244353: u64 = 998244353;
const C1000000007: u64 = 1000000007;

#[macro_export]
#[cfg(debug_assertions)] // for debug build
macro_rules! md { // stands for my_dbg
    ($($arg:expr),* $(,)?) => {{
        eprint!("[{}:{}] ", file!(), line!());

        let mut _first = true;
        $(
            if !_first {
                eprint!(", ");
            }
            eprint!("{}: {}", stringify!($arg), $arg);
            _first = false;
        )*
        eprintln!();
    }};
}

#[macro_export]
#[cfg(not(debug_assertions))] // for release build
macro_rules! md {
    ($($arg:expr),* $(,)?) => {{
        // do nothing
    }};
}

trait AsciiExt {
    fn to_idx(self) -> usize;
}

impl AsciiExt for char {
    fn to_idx(self) -> usize {
        (self as u8 - b'a') as usize
    }
}

impl AsciiExt for u8 {
    fn to_idx(self) -> usize {
        (self - b'a') as usize
    }
}

trait UsizeExt {
    fn to_char(self) -> char;
}

impl UsizeExt for usize {
    fn to_char(self) -> char {
        (self as u8 + b'a') as char
    }
}
