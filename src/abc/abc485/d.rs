#![allow(unused_imports)]
#![allow(unused_macros)]
#![allow(dead_code)]
#![allow(non_snake_case)]

use itertools::{Itertools, iproduct};
use memoise::memoise;
use num_integer::gcd;
use proconio::input;
use proconio::marker::{Bytes, Chars, Usize1};
use rand::Rng;
use std::cmp::{Ordering, Reverse, max, min};
use std::collections::btree_map::Entry;
use std::collections::{
    BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque,
};
use std::io::{BufWriter, Write, stdout};
use std::mem::swap;
use std::ops::Bound::{self, Excluded, Included, Unbounded};

#[allow(unused_variables)]
fn main() {
    input! {
        n: usize,
        S: Chars,
    }
    let mut left = 0;
    {
        let mut ok = vec![false; 3];
        for i in 0..n {
            ok[S[i].to_idx()] = true;
            if ok.iter().all(|&v| v) {
                left = i;
                break;
            }
        }
    }
    let mut right = 0;
    {
        let mut ok = vec![false; 3];
        for i in (0..n).rev() {
            ok[S[i].to_idx()] = true;
            if ok.iter().all(|&v| v) {
                right = i;
                break;
            }
        }
    }
    md!(left, right);
    if left >= right {
        println!("0");
        return;
    }
    let mut T = vec![];

    for i in left + 1..right {
        let v = S[i].to_idx();
        T.push(v);
    }
    let n = T.len();
    let _ = S;
    md!(T.iter().join(" "));

    let mut counts = vec![0; 3];
    let mut ans = 0;
    let mut l = 0;
    for r in 0..n {
        counts[T[r]] += 1;
        if counts.iter().any(|&v| v == 0usize) {
            continue;
        }
        loop {
            ans += n - r;
            md!(l, r, ans);
            md!(counts.iter().join(" "));
            counts[T[l]] -= 1;
            l += 1;
            if counts.iter().any(|&v| v == 0) {
                break;
            }
        }
    }
    println!("{}", ans);
}

const INF_I64: i64 = 1 << 60;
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
        (self as u8 - b'A') as usize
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
