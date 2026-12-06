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
        n: usize, k: usize,
        UV: [(Usize1, Usize1); n - 1],
        C: [i64; n],
    }
    let mut tree = vec![vec![]; n];
    for &(u, v) in &UV {
        tree[u].push(v);
        tree[v].push(u);
    }

    let (_, ans) = dfs(&tree, 0, INF_USIZE, n, k, &C);
    println!("{}", ans);
}

fn dfs(
    tree: &Vec<Vec<usize>>,
    v: usize,
    from: usize,
    n: usize,
    k: usize,
    C: &Vec<i64>,
) -> (i64, i64) {
    let mut cost_list = vec![];
    let mut base_cost = 0;
    for &nv in &tree[v] {
        if nv == from {
            continue;
        }
        let (ok, ng) = dfs(tree, nv, v, n, k, C);
        base_cost += ok;
        let cost = ok - ng;
        assert!(cost >= 0);
        cost_list.push(cost);
    }
    cost_list.sort_unstable();
    cost_list.reverse();
    // ok // haeteru
    let ok = {
        let mut min_ok = INF_I64;
        let mut idx = 0;
        let mut total_cost = 0;
        for i in 1.. {
            let k = if i == 1 { k - 1 } else { k };
            let mut all_used = false;
            for _ in 0..k {
                if idx == cost_list.len() {
                    all_used = true;
                    break;
                }
                total_cost += cost_list[idx];
                idx += 1;
                if idx == cost_list.len() {
                    all_used = true;
                    break;
                }
            }
            min_ok = min_ok.min(base_cost + i * C[v] - total_cost);
            if all_used {
                break;
            }
        }
        min_ok
    };

    let ng = {
        let mut min_ok = base_cost;
        let mut idx = 0;
        let mut total_cost = 0;
        let mut all_used = false;
        for i in 1.. {
            for _ in 0..k {
                if idx == cost_list.len() {
                    all_used = true;
                    break;
                }
                total_cost += cost_list[idx];
                idx += 1;
                if idx == cost_list.len() {
                    all_used = true;
                    break;
                }
            }
            min_ok = min_ok.min(base_cost + i * C[v] - total_cost);
            if all_used {
                break;
            }
        }
        min_ok
    };

    md!(v, ok, ng);
    (ok, ng)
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
