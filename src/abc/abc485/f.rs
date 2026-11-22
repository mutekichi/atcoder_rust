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
        n: usize, m: usize,
        CV: [(usize, i64); n],
    }
    let mut values = vec![vec![]; m + 1];
    let mut free_total = 0;

    for &(c, v) in &CV {
        free_total += v;
        values[c].push(v);
    }
    for i in 0..m + 1 {
        values[i].sort_unstable();
        for j in 1..values[i].len() {
            values[i][j] += values[i][j - 1];
        }
    }

    let mut L = vec![INF_I64; n + 1];
    L[0] = 0;
    let mut ans = vec![free_total];

    for i in (0..m).rev() {
        let values = &values[i + 1];
        md!(i, values.iter().join(" "));
        let len = values.len();
        for j in 0..n + 1 {
            if L[j] != INF_I64 {
                L[j] += j as i64;
            }
        }
        for j in (0..n + 1).rev() {
            for k in 1..=min(len, j) {
                L[j] = L[j].min(L[j - k] + values[len - k]);
            }
        }
        if len > 0 {
            free_total -= values[0];
        }
        let mut max_val = 0;
        for j in 0..n + 1 {
            if L[j] < m as  {
                max_val = max_val.max(L[j]);
            }
        }
        ans.push(free_total + max_val);
    }
    println!("{}", ans.iter().rev().join(" "));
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
