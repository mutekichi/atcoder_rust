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
        n: usize, q: usize,
        LR: [(i64, i64); n],
        SE: [(i64, i64); q],
    }
    let mut ans = vec![0; q];
    {
        let mut data = vec![];
        for i in 0..n {
            let (l, r) = LR[i];
            data.push((r, 0));
        }
        for i in 0..q {
            let (s, e) = SE[i];
            data.push((s, INF_USIZE + i));
        }
        data.sort_unstable();
        let mut cnt = 0;
        for (t, i) in data {
            if i > 0 {
                let i = i - INF_USIZE;
                md!(t, i);
                ans[i] += cnt;
            } else {
                md!(t, 100);
                cnt += 1;
            }
        }
    }
    md!(ans.iter().join(" "));
    {
        let mut data = vec![];
        for i in 0..n {
            let (l, r) = LR[i];
            data.push((l, INF_USIZE));
        }
        for i in 0..q {
            let (s, e) = SE[i];
            data.push((e, i));
        }
        data.sort_unstable();
        data.reverse();
        let mut cnt = 0;
        for (t, i) in data {
            if i != INF_USIZE {
                ans[i] += cnt;
            } else {
                cnt += 1;
            }
        }
    }
    for i in 0..q {
        println!("{}", ans[i]);
    }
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
