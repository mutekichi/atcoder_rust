#![allow(unused_imports)]
#![allow(unused_macros)]
#![allow(dead_code)]
#![allow(non_snake_case)]

use itertools::{Itertools, iproduct};
use memoise::memoise;
use num_integer::gcd;
use proconio::input;
use proconio::marker::{Bytes, Chars, Usize1};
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
        n: usize, m: usize, q: usize, S: Chars,
        UV: [(Usize1, Usize1); m],
        X: [Usize1; q],
    }

    pub type Mint3 = ModInt<3>;
    let mut graph = vec![vec![]; n];
    for &(u, v) in &UV {
        graph[u].push(v);
        graph[v].push(u);
    }
    let S = S
        .iter()
        .map(|c| if *c == '0' { false } else { true })
        .collect::<Vec<bool>>();

    let mut wildcards = vec![false; n];
    for i in 0..n {
        if graph[i].len() > 2 {
            wildcards[i] = true;
        }
    }

    if false {
        /*
        let mut bitstring = 0;
        for i in 0..n {
            if S[i] {
                bitstring += 1 << (n - 1 - i);
            }
        }
        let mut graph = vec![vec![false; n]; n];
        for &(u, v) in &UV {
            graph[u][v] = true;
            graph[v][u] = true;
        }

        let mut set = BTreeSet::new();
        let mut rng = rand::rng();
        for _ in 0..10000000 {
            let mut p: Vec<usize> = (0..n).collect();
            p.shuffle(&mut rng);
            let k = 3;
            p.truncate(k);
            let (a, b, c) = (p[0], p[1], p[2]);
            if graph[a][b] && graph[b][c] {
                bitstring ^= 1 << a;
                bitstring ^= 1 << b;
                bitstring ^= 1 << c;
            }
            set.insert(bitstring);
        }

        println!("{}", set.len());
        for i in 0..(1 << n) {
            if !set.contains(&i) {
                println!("{:0width$b}", i, width = n);
            }
        }
        */
    } else {
        if !wildcards.iter().any(|v| *v) {
            if n == m {
                // complete loop
                if n % 3 != 0 {
                    for _ in 0..q {
                        println!("Yes");
                    }
                    return;
                } else {
                    let start = 0;
                    let mut v = start;
                    let mut mods = vec![None; n];
                    let mut score = Mint3::new(0);
                    for _ in 0..n {
                        mods[v] = Some(score);
                        score += 1;
                        for i in 0..2 {
                            if mods[graph[v][i]].is_none() {
                                v = graph[v][i];
                                break;
                            }
                        }
                    }
                    let mut states = vec![false; 3];
                    for i in 0..n {
                        if S[i] {
                            states[mods[i].unwrap().val()] ^= true;
                        }
                    }
                    for i in 0..q {
                        let i = X[i];
                        states[mods[i].unwrap().val()] ^= true;
                        // println!(
                        //     "{}",
                        //     states
                        //         .iter()
                        //         .map(|v| if *v { '1' } else { '0' })
                        //         .join(" ")
                        // );
                        if states.iter().all(|v| !*v)
                            || states.iter().all(|v| *v)
                        {
                            println!("Yes");
                        } else {
                            println!("No");
                        }
                    }
                }
            } else {
                // complete line
                assert!(n == m + 1);
                let mut v = INF_USIZE;
                for i in 0..n {
                    if graph[i].len() == 1 {
                        v = i;
                        break;
                    }
                }
                let start = v;
                md!(start);
                let mut mods = vec![None; n];
                let mut score = Mint3::new(0);
                loop {
                    md!(v);
                    mods[v] = Some(score);
                    score += 1;
                    if graph[v].len() == 1 && v != start {
                        break;
                    }
                    for i in 0..2 {
                        if mods[graph[v][i]].is_none() {
                            v = graph[v][i];
                            break;
                        }
                    }
                }
                let mut states = vec![false; 3];
                for i in 0..n {
                    if S[i] {
                        states[mods[i].unwrap().val()] ^= true;
                    }
                }
                for i in 0..q {
                    let i = X[i];
                    states[mods[i].unwrap().val()] ^= true;
                    if states.iter().all(|v| !*v)
                        || states.iter().all(|v| *v)
                    {
                        println!("Yes");
                    } else {
                        println!("No");
                    }
                }
                return;
            }
        } else {
            let start = {
                let mut ret = INF_USIZE;
                for i in 0..n {
                    if wildcards[i] {
                        ret = i;
                        break;
                    }
                }
                ret
            };
            let mut seen = vec![false; n];
            let mut pq = VecDeque::new();

            let mut ok = false;

            pq.push_back((start, INF_USIZE, Mint3::new(0)));
            seen[start] = true;
            while let Some((v, from, state)) = pq.pop_front() {
                if state.val() == 0 {
                    wildcards[v] = true;
                } else {
                    if wildcards[v] {
                        ok = true;
                    }
                }
                for &nv in &graph[v] {
                    if !seen[nv] && nv != from {
                        seen[nv] = true;
                        pq.push_back((nv, v, state + 1));
                    }
                }
            }
            if ok {
                for _ in 0..q {
                    println!("Yes");
                }
            } else {
                let mut parity = false;
                for i in 0..n {
                    if S[i] && !wildcards[i] {
                        parity = !parity;
                    }
                }
                for i in 0..q {
                    let i = X[i];
                    if !wildcards[i] {
                        parity = !parity;
                    }
                    if !parity {
                        println!("Yes");
                    } else {
                        println!("No");
                    }
                }
            }
        }
    }

    // 1 contains any loop which has length L >= 4

    // 2 contains multiple loops of length L = 3
    // 2.1 everything is ok

    // 2.2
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

// The implementations below were created using generative AI before the contest and published at
// https://github.com/mutekichi/atcoder_rust.
// These implementations may have been modified after being copied.
// FOR TEMPLATE INJECTIONS

use std::fmt;
use std::iter::{Product, Sum};
use std::ops::{
    Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign,
};

pub type Mint998 = ModInt<998_244_353>;
pub type Mint107 = ModInt<1_000_000_007>;

#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ModInt<const M: u64> {
    val: u64,
}

impl<const M: u64> ModInt<M> {
    pub fn new(x: i64) -> Self {
        let mut x = x % M as i64;
        if x < 0 {
            x += M as i64;
        }
        ModInt { val: x as u64 }
    }

    pub fn val(&self) -> usize {
        self.val as usize
    }

    pub fn pow(
        &self,
        mut exp: u64,
    ) -> Self {
        let mut base = self.val;
        let mut res = 1;
        while exp > 0 {
            if exp % 2 == 1 {
                res = (res * base) % M;
            }
            base = (base * base) % M;
            exp /= 2;
        }
        ModInt { val: res }
    }

    pub fn inv(&self) -> Self {
        self.pow(M - 2)
    }
}

impl<const M: u64> fmt::Display for ModInt<M> {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(f, "{}", self.val)
    }
}

impl<const M: u64> fmt::Debug for ModInt<M> {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(f, "{}", self.val)
    }
}

impl<const M: u64> From<i64> for ModInt<M> {
    fn from(item: i64) -> Self {
        ModInt::new(item)
    }
}

impl<const M: u64> From<u64> for ModInt<M> {
    fn from(item: u64) -> Self {
        ModInt::new(item as i64)
    }
}

impl<const M: u64> From<usize> for ModInt<M> {
    fn from(item: usize) -> Self {
        ModInt::new(item as i64)
    }
}

impl<const M: u64> From<i32> for ModInt<M> {
    fn from(item: i32) -> Self {
        ModInt::new(item as i64)
    }
}

impl<const M: u64> From<u32> for ModInt<M> {
    fn from(item: u32) -> Self {
        ModInt::new(item as i64)
    }
}

impl<const M: u64> Neg for ModInt<M> {
    type Output = Self;
    fn neg(self) -> Self {
        ModInt::new(-(self.val as i64))
    }
}

impl<const M: u64> Sum for ModInt<M> {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(ModInt::new(0), |a, b| a + b)
    }
}

impl<const M: u64> Product for ModInt<M> {
    fn product<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(ModInt::new(1), |a, b| a * b)
    }
}

impl<const M: u64> Add for ModInt<M> {
    type Output = Self;
    fn add(
        self,
        other: Self,
    ) -> Self {
        let mut res = self.val + other.val;
        if res >= M {
            res -= M;
        }
        ModInt { val: res }
    }
}

impl<const M: u64> AddAssign for ModInt<M> {
    fn add_assign(
        &mut self,
        other: Self,
    ) {
        *self = *self + other;
    }
}

impl<const M: u64> Sub for ModInt<M> {
    type Output = Self;
    fn sub(
        self,
        other: Self,
    ) -> Self {
        let mut res = self.val;
        if res < other.val {
            res += M;
        }
        res -= other.val;
        ModInt { val: res }
    }
}

impl<const M: u64> SubAssign for ModInt<M> {
    fn sub_assign(
        &mut self,
        other: Self,
    ) {
        *self = *self - other;
    }
}

impl<const M: u64> Mul for ModInt<M> {
    type Output = Self;
    fn mul(
        self,
        other: Self,
    ) -> Self {
        ModInt {
            val: (self.val * other.val) % M,
        }
    }
}

impl<const M: u64> MulAssign for ModInt<M> {
    fn mul_assign(
        &mut self,
        other: Self,
    ) {
        *self = *self * other;
    }
}

impl<const M: u64> Div for ModInt<M> {
    type Output = Self;
    fn div(
        self,
        other: Self,
    ) -> Self {
        self * other.inv()
    }
}

impl<const M: u64> DivAssign for ModInt<M> {
    fn div_assign(
        &mut self,
        other: Self,
    ) {
        *self = *self / other;
    }
}

macro_rules! impl_modint_ops {
    ($($t:ty),*) => {
        $(
            impl<const M: u64> Add<$t> for ModInt<M> {
                type Output = Self;
                fn add(self, other: $t) -> Self { self + ModInt::from(other) }
            }
            impl<const M: u64> Sub<$t> for ModInt<M> {
                type Output = Self;
                fn sub(self, other: $t) -> Self { self - ModInt::from(other) }
            }
            impl<const M: u64> Mul<$t> for ModInt<M> {
                type Output = Self;
                fn mul(self, other: $t) -> Self { self * ModInt::from(other) }
            }
            impl<const M: u64> Div<$t> for ModInt<M> {
                type Output = Self;
                fn div(self, other: $t) -> Self { self / ModInt::from(other) }
            }
            impl<const M: u64> AddAssign<$t> for ModInt<M> {
                fn add_assign(&mut self, other: $t) { *self = *self + other; }
            }
            impl<const M: u64> SubAssign<$t> for ModInt<M> {
                fn sub_assign(&mut self, other: $t) { *self = *self - other; }
            }
            impl<const M: u64> MulAssign<$t> for ModInt<M> {
                fn mul_assign(&mut self, other: $t) { *self = *self * other; }
            }
            impl<const M: u64> DivAssign<$t> for ModInt<M> {
                fn div_assign(&mut self, other: $t) { *self = *self / other; }
            }
            impl<const M: u64> Add<ModInt<M>> for $t {
                type Output = ModInt<M>;
                fn add(self, other: ModInt<M>) -> ModInt<M> { ModInt::from(self) + other }
            }
            impl<const M: u64> Sub<ModInt<M>> for $t {
                type Output = ModInt<M>;
                fn sub(self, other: ModInt<M>) -> ModInt<M> { ModInt::from(self) - other }
            }
            impl<const M: u64> Mul<ModInt<M>> for $t {
                type Output = ModInt<M>;
                fn mul(self, other: ModInt<M>) -> ModInt<M> { ModInt::from(self) * other }
            }
            impl<const M: u64> Div<ModInt<M>> for $t {
                type Output = ModInt<M>;
                fn div(self, other: ModInt<M>) -> ModInt<M> { ModInt::from(self) / other }
            }
        )*
    };
}

impl_modint_ops!(i32, i64, u32, u64, usize);

impl<const M: u64> proconio::source::Readable for ModInt<M> {
    type Output = Self;
    fn read<R: std::io::BufRead, S: proconio::source::Source<R>>(
        source: &mut S
    ) -> Self {
        let val = i64::read(source);
        ModInt::new(val)
    }
}

impl<const M: u64> Default for ModInt<M> {
    fn default() -> Self {
        ModInt::new(0)
    }
}
