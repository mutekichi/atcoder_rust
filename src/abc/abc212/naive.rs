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
        q: usize,
        mut ABST: [(Usize1, Usize1, i64, i64); m],
        XYZ: [(i64, Usize1, i64); q],
    }

    ABST.sort_unstable_by_key(|&(_, _, s, _)| s);
    let mut out = BufWriter::new(stdout().lock());

    // 各クエリで全バスを走査する。全体で O(M log M + QM)。
    for (x, y, z) in XYZ {
        let mut city = y;
        let mut time = 2 * x;
        let deadline = 2 * z;
        let mut riding = None;

        for &(a, b, s, t) in &ABST {
            // 出発・到着時刻の +0.5 を、時刻を2倍して整数で扱う。
            let departure = 2 * s + 1;
            let arrival = 2 * t + 1;
            if departure > deadline {
                break;
            }
            if a != city || departure < time {
                continue;
            }

            if arrival > deadline {
                riding = Some((a, b));
                break;
            }
            city = b;
            time = arrival;
        }

        if let Some((a, b)) = riding {
            writeln!(out, "{} {}", a + 1, b + 1).unwrap();
        } else {
            writeln!(out, "{}", city + 1).unwrap();
        }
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
