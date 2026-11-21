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
        A: [i64; n],
    }
    let mut data = vec![0];
    for i in 0..n {
        let a = A[i];
        data.push(data[i] + a);
    }
    let mut max_from_left = vec![0];
    let mut min_from_left = vec![0];
    let mut max_from_right = vec![data[n]];
    let mut min_from_right = vec![data[n]];
    for i in 1..n + 1 {
        max_from_left.push(max_from_left[i - 1].max(data[i]));
        min_from_left.push(min_from_left[i - 1].min(data[i]));
    }
    for i in 0..n {
        max_from_right.push(max_from_right[i].max(data[n - 1 - i]));
        min_from_right.push(min_from_right[i].min(data[n - 1 - i]));
    }
    max_from_right.reverse();
    min_from_right.reverse();
    md!(max_from_right.iter().join(" "));
    md!(min_from_right.iter().join(" "));
    let mut ans = max_from_left[n] - min_from_left[n];

    for i in 0..n {
        let max = max(max_from_left[i], max_from_right[i + 1] - A[i] * 2);
        let min = min(min_from_left[i], min_from_right[i + 1] - A[i] * 2);
        ans = ans.max(max - min);
    }
    println!("{}", ans + 1);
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
