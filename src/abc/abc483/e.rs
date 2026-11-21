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
        m: usize,
        S: [Chars; n],
    }
    let mut ans = 0;
    // dist = 2
    for i in 0..m - 1 {
        for j in i + 1..m {
            let mut counter = BTreeMap::new();
            for s in &S {
                let mut t = Vec::with_capacity(m - 2);
                for k in 0..m {
                    if k != i && k != j {
                        t.push(s[k].clone());
                    }
                }
                *counter
                    .entry(t.iter().collect::<String>())
                    .or_insert(0) += 1usize;
            }
            for (_, count) in counter {
                ans += count * (count - 1) / 2;
            }
        }
    }
    md!(ans);

    // dist = 1
    for i in 0..m {
        let mut counter = BTreeMap::new();
        for s in &S {
            let mut t = Vec::with_capacity(m - 1);
            for k in 0..m {
                if k != i {
                    t.push(s[k].clone());
                }
            }
            *counter.entry(t.iter().collect::<String>()).or_insert(0) +=
                1usize;
        }
        for (_, count) in counter {
            ans -= (m - 2) * count * (count - 1) / 2;
        }
    }
    md!(ans);

    // dist = 0
    let factor = if m == 2 {
        0
    } else if m == 3 {
        1
    } else if m == 4 {
        3
    } else if m == 5 {
        6
    } else {
        10
    };
    md!(factor);
    let mut counter = BTreeMap::new();
    for s in &S {
        let mut t = Vec::with_capacity(m - 1);
        for k in 0..m {
            t.push(s[k].clone());
        }
        *counter.entry(t.iter().collect::<String>()).or_insert(0) +=
            1usize;
    }
    for (s, count) in counter {
        md!(s, count);
        ans += factor * count * (count - 1) / 2;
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
