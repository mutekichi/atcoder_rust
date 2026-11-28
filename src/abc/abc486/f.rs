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
use std::collections::btree_map::{Entry, Range};
use std::collections::{
    BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque,
};
use std::io::{BufWriter, Write, stdout};
use std::mem::swap;
use std::ops::Bound::{self, Excluded, Included, Unbounded};

#[allow(unused_variables)]
fn main() {
    input! {
        t: usize,
    }

    for _ in 0..t {
        input! {
            n: usize, m: i128,
            mut AB: [(i128, i128); n],
        }
        AB.sort_unstable();
        AB.reverse();
        let mut intervals = RangeSet::new();
        let mut data = vec![];
        for (a, b) in AB {
            md!(a, b);
            let mut left = a;
            let mut rem = b;
            let mut to_add = 0;
            while let Some((&l, &r)) =
                intervals.map.range(left..left + rem).next()
            {
                md!(l, r, left, rem);
                let counts = l - left;
                if counts > 0 {
                    md!(to_add, to_add + counts);
                    data.push((to_add, to_add + counts));
                    intervals.insert(left, l);
                    left = r;
                    rem -= counts;
                }
                to_add = r - a;
                if false {
                    println!(
                        "{}",
                        (0..15)
                            .map(|i| if intervals.contains(i) {
                                '#'
                            } else {
                                '.'
                            })
                            .join("")
                    );
                }
            }
            intervals.insert(left, left + rem);
            if rem > 0 {
                md!(to_add, to_add + rem);
                data.push((to_add, to_add + rem));
            }
        }
        if false {
            println!(
                "{}",
                data.iter()
                    .map(|(a, b)| format!("({} {})", a, b))
                    .join("\n")
            );
        }
        let mut numbers = vec![];
        for &(a, b) in &data {
            numbers.push(a);
            numbers.push(b);
        }
        let cc = CoordinateCompression::new(numbers);
        let mut imos = vec![0i128; cc.size()];
        for &(a, b) in &data {
            imos[cc.compress(&a)] += 1;
            imos[cc.compress(&b)] -= 1;
        }
        for i in 1..imos.len() {
            imos[i] += imos[i - 1];
        }
        for i in 0..imos.len() {
            md!(imos[i], cc.decompress(i));
        }
        let mut accum = 0;
        let mut accum_types = 0;
        let mut data = BTreeMap::new();
        for i in 0..imos.len() - 1 {
            let left = cc.decompress(i);
            let right = cc.decompress(i + 1);
            let count = imos[i];
            if count == 0 {
                continue;
            }
            md!(i, left, right, count);
            let total = count * (left + right - 1) * (right - left) / 2;
            md!(total);
            accum += total;
            accum_types += (right - left) * count;
            // data.push((accum, left, right, count));
            data.insert(accum, (left, right, count, accum_types));
            md!(accum, left, right, count, accum_types);
        }
        if let Some((&accum, &(left, right, count, accum_types))) =
            data.range(m..).next()
        {
            let prev_types = accum_types - (right - left) * count;
            let total = count * (left + right - 1) * (right - left) / 2;
            let prev_accum = accum - total;
            let rem = m - prev_accum;
            md!(accum, prev_accum);
            md!(prev_types, prev_accum, rem);

            let mut ok = left;
            let mut ng = right + 1;

            md!(rem, left, right, count);
            md!("begin bin");
            // find max ok that satisfies Sum( [left..ok) ) * count <= rem
            while ok.abs_diff(ng) > 1 {
                let mid = (ok + ng) / 2;
                md!(ok, ng, mid);
                let counts = count * (left + mid - 1) * (mid - left) / 2;
                md!(counts);

                if counts <= rem {
                    ok = mid;
                } else {
                    ng = mid;
                }
            }
            md!("end bin");
            let counts = count * (left + ok - 1) * (ok - left) / 2;
            let rem = rem - counts;
            md!(ok, rem, left, counts, prev_types);
            let remrem = rem / ok;
            md!(prev_types, remrem);
            println!("{}", prev_types + (ok - left) * count + remrem);
        } else {
            println!("{}", accum_types);
        }
    }
}

const INF_I64: i128 = 1 << 60;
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

// The implementations below were created using generative AI before the contest and published at
// https://github.com/mutekichi/atcoder_rust.
// These implementations may have been modified after being copied.
// FOR TEMPLATE INJECTIONS

/// Coordinate Compression (Zaatsu)
///
/// Compresses a set of values into indices [0, N-1] preserving order.
///
/// # Examples
///
/// ```
/// use atcoder_rust::template::utils::coordinate_compression::CoordinateCompression;
///
/// let data = vec![100, 2, 100, 50, 2];
/// let cc = CoordinateCompression::new(data);
///
/// assert_eq!(cc.size(), 3); // {2, 50, 100}
/// assert_eq!(cc.compress(&2), 0);
/// assert_eq!(cc.compress(&50), 1);
/// assert_eq!(cc.compress(&100), 2);
/// assert_eq!(cc.decompress(1), 50);
/// ```
#[derive(Debug, Clone)]
pub struct CoordinateCompression<T> {
    pub xs: Vec<T>,
}

impl<T: Ord + Clone + Copy> CoordinateCompression<T> {
    /// Constructs a new `CoordinateCompression` from a vector of values.
    ///
    /// Duplicates are removed and the values are sorted.
    pub fn new(mut data: Vec<T>) -> Self {
        data.sort();
        data.dedup();
        CoordinateCompression { xs: data }
    }

    /// Returns the compressed index for the given value.
    ///
    /// # Panics
    /// Panics if the value is not found (use `binary_search` directly if handling missing values).
    pub fn compress(
        &self,
        val: &T,
    ) -> usize {
        self.xs
            .binary_search(val)
            .expect("Value not found in compressed coordinates")
    }

    /// Returns the original value for the given compressed index.
    pub fn decompress(
        &self,
        i: usize,
    ) -> T {
        self.xs[i]
    }

    /// Returns the number of unique values.
    pub fn size(&self) -> usize {
        self.xs.len()
    }
}

#[derive(Debug, Clone)]
pub struct RangeSet {
    map: BTreeMap<i128, i128>,
}

impl RangeSet {
    pub fn new() -> Self {
        Self {
            map: BTreeMap::new(),
        }
    }

    // Adds [l, r) and returns the increased length.
    pub fn insert(
        &mut self,
        mut l: i128,
        mut r: i128,
    ) -> i128 {
        if l >= r {
            return 0;
        }
        let mut added = r - l;

        if let Some((&l0, &r0)) = self.map.range(..=l).next_back() {
            if r0 >= l {
                l = l0;
                r = r.max(r0);
                added -= r0 - l0;
                self.map.remove(&l0);
            }
        }

        let mut to_remove = Vec::new();
        for (&l1, &r1) in self.map.range(l..) {
            if l1 > r {
                break;
            }
            r = r.max(r1);
            added -= r1 - l1;
            to_remove.push(l1);
        }

        for key in to_remove {
            self.map.remove(&key);
        }

        self.map.insert(l, r);
        added
    }

    // Removes [l, r) and returns the decreased length.
    pub fn erase(
        &mut self,
        l: i128,
        r: i128,
    ) -> i128 {
        if l >= r {
            return 0;
        }
        let mut removed = 0;

        if let Some((&l0, &r0)) = self.map.range(..=l).next_back() {
            if r0 > l {
                removed += r0.min(r) - l;
                self.map.remove(&l0);
                if l0 < l {
                    self.map.insert(l0, l);
                }
                if r0 > r {
                    self.map.insert(r, r0);
                }
            }
        }

        let mut to_remove = Vec::new();
        let mut to_insert = Vec::new();
        for (&l1, &r1) in self.map.range(l..) {
            if l1 >= r {
                break;
            }
            to_remove.push(l1);
            if r1 <= r {
                removed += r1 - l1;
            } else {
                removed += r - l1;
                to_insert.push((r, r1));
            }
        }

        for key in to_remove {
            self.map.remove(&key);
        }
        for (nl, nr) in to_insert {
            self.map.insert(nl, nr);
        }

        removed
    }

    // Returns the range [l, r) containing x.
    pub fn get(
        &self,
        x: i128,
    ) -> Option<(i128, i128)> {
        if let Some((&l, &r)) = self.map.range(..=x).next_back() {
            if r > x {
                return Some((l, r));
            }
        }
        None
    }

    pub fn contains(
        &self,
        x: i128,
    ) -> bool {
        self.get(x).is_some()
    }

    // Returns the minimum excluded value >= x.
    pub fn mex(
        &self,
        x: i128,
    ) -> i128 {
        if let Some((_, r)) = self.get(x) { r } else { x }
    }
}
