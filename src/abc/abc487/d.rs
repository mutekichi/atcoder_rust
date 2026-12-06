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
        mut S: [(i64, i64); n],
        mut T: [(i64, i64); m],
    }
    if n == 1 {
        if m == 1 || m == 2 {
            println!("{}", m);
            for i in 0..m {
                println!("{} {}", T[i].0 - S[0].0, T[i].1 - S[0].1);
            }
        } else {
            println!("{}", -1);
        }
        return;
    }

    S.sort_unstable();
    T.sort_unstable();
    let mut seen = BTreeSet::new();

    let ans = [
        (T[0].0 - S[0].0, T[0].1 - S[0].1, 1),
        (T[m - 1].0 - S[n - 1].0, T[m - 1].1 - S[n - 1].1, 2),
    ];
    for &(diff_y, diff_x, count) in &ans {
        let mut set_t = BTreeSet::new();
        for &(y, x) in &T {
            set_t.insert((y, x));
        }

        for i in 0..n {
            let target = (S[i].0 + diff_y, S[i].1 + diff_x);
            if set_t.contains(&target) {
                seen.insert(target);
            } else {
                println!("{}", -1);
                return;
            }
        }
        if seen.len() == m {
            println!("{}", count);
            for i in 0..count {
                println!("{} {}", ans[i].0, ans[i].1);
            }
            return;
        }
    }
    println!("{}", -1);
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
