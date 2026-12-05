#![allow(unused_imports)]
#![allow(unused_macros)]
#![allow(dead_code)]
#![allow(non_snake_case)]

use itertools::{Itertools, iproduct};
use memoise::memoise;
use num_integer::gcd;
use proconio::input;
use proconio::marker::{Bytes, Chars, Usize1};
use rand::prelude::*;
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

#[allow(unused_variables)]
fn main() {
    input! {
        _: usize, s: usize,
    }
    let start_time = Instant::now();
    let mut best_diff = INF_USIZE;
    let mut A = vec![];
    let mut k = 0;
    let mut count = 0;

    while start_time.elapsed().as_millis() < 1000 {
        let (temp_A, temp_k) = make_A_k();
        let ans = solve(&temp_A, temp_k);
        let diff = ans.abs_diff(best_diff);
        if diff < best_diff {
            A = temp_A.clone();
            k = temp_k.clone();
            best_diff = diff;
        }
        count += 1;

        eprintln!("SCORE: {:060b}", ans);
    }

    eprintln!("TRIALS: {}", count);
    eprintln!("TARGET: {:060b}", s);
    eprintln!("MYBEST: {:060b}", solve(&A, k));

    println!("{}", k);
    println!("{}", A.iter().join(" "));
}

fn make_A_k() -> (Vec<usize>, usize) {
    let k = 1 << 12;
    let mut rng = rand::rng();
    let mut A = vec![];
    let divisor = rng.random_range(28..=42);
    for _ in 0..N {
        A.push(k / divisor + rng.random_range(0..=k / 200));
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
