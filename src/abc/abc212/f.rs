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
    let mut ranges = vec![BTreeMap::new(); n];
    for i in 0..n {
        ranges[i].insert(INF_I64, INF_USIZE);
    }
    ABST.sort_by_key(|w| Reverse(w.3));
    let mut routes = vec![];

    for (a, b, s, t) in ABST {
        let (&time, &idx) = ranges[b].range(t..).next().unwrap();
        let idx = if time == INF_I64 { routes.len() } else { idx };
        ranges[a].insert(s, idx);
        if time == INF_I64 {
            routes.push(BTreeMap::new());
        }
        routes[idx].insert((s, t), (a, b));
    }
    for i in 0..n {
        md!("range: {}", i);
        for (&time, &idx) in ranges[i].iter() {
            md!("{} {}", time, idx);
        }
    }
    for i in 0..routes.len() {
        eprintln!("route {}", i);
        for (&(s, t), &(a, b)) in &routes[i] {
            eprintln!("{} at {} -> {} at {}", a, s, b, t);
        }
    }
    for (x, y, z) in XYZ {
        md!(x, y, z);
        if let Some((_, &idx)) = ranges[y].range(x..z).next() {
            if idx == INF_USIZE {
                println!("{}", y + 1);
            } else {
                let route = &routes[idx];
                for (&(s, t), &(a, b)) in route.iter() {
                    println!("{} at {} -> {} at {}", a, s, b, t);
                }

                if let Some((&(s, t), &(a, b))) =
                    route.range(..(z, 0)).next_back()
                {
                    if z <= t {
                        println!("{} {}", a + 1, b + 1);
                    } else {
                        println!("{}", b + 1);
                    }
                } else {
                    unreachable!();
                }
            }
        } else {
            println!("{}", y + 1);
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
