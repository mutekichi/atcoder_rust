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
        mut P: [Usize1; n],
    }
    let mut pow_table = vec![Mint998::new(1)];
    for i in 0..300_010 {
        pow_table.push(pow_table[i] * 2);
    }

    let mut left = 0;
    let mut right = n - 1;
    let mut ans = Mint998::new(0);
    let mut straight = true;
    let mut st = SegmentTree::new(&vec![0; n], |a, b| a + b, 0);

    while left < right {
        if (P[left] < P[right]) == straight {
            let p = if straight { P[right] } else { P[left] };
            let idx = p - st.query(0, p);
            assert!(st.get(p) == 0);
            st.update(p, 1);
            md!(right, left, p, idx);
            if idx == right - left {
                ans += 0;
            } else {
                ans += pow_table[right - left - idx - 1];
            }
            if straight {
                right -= 1;
            } else {
                left += 1;
            }
        } else {
            let p = if straight { P[left] } else { P[right] };
            let idx = p - st.query(0, p);
            assert!(st.get(p) == 0);
            st.update(p, 1);
            ans += 1;
            if idx == right - left {
                ans += 0;
            } else {
                ans += pow_table[right - left - idx - 1];
            }
            if !straight {
                right -= 1;
            } else {
                left += 1;
            }
            straight = !straight;
        }
    }
    println!("{}", ans);

    if false {
        if true {
            println!("        {}", P.iter().join(" "));
            let mut ans = Mint998::new(0);
            let mut flags = vec![false, false];
            f(&mut P, 0, n, &mut ans, 0, &mut flags);
            println!("{}", ans);
        }

        if false {
            let mut flags = vec![false, false];
            let mut counter = BTreeMap::new();
            for Q in (0..n).permutations(n) {
                let mut P = Q.clone();
                let mut ans = Mint998::new(0);
                f(&mut P, 0, n, &mut ans, 0, &mut flags);
                if ans.val() == 2u64.pow(n as u32 - 2) {
                    println!("{}", Q.iter().join(" "));
                }
                *counter.entry(ans.val()).or_insert(0) += 1;
            }
            for (&val, &count) in counter.iter() {
                println!("{}, {}", val, count);
            }
        }
    }
}

fn reverse(
    P: &mut Vec<usize>,
    l: usize,
    r: usize,
) {
    let mut vec = vec![];
    for i in l..r {
        vec.push(P[i]);
    }
    for i in 0..vec.len() {
        P[l + i] = vec[vec.len() - 1 - i];
    }
}

fn f(
    P: &mut Vec<usize>,
    l: usize,
    r: usize,
    ans: &mut Mint998,
    level: usize,
    flags: &mut Vec<bool>,
) {
    if l + 1 < r {
        // eprintln!("op:{} {} {}", " ".repeat(level), l, r);
    }
    if l == 1 && flags[0] == false {
        // println!("ans: {}, {}", ans, P.iter().join(" "));
        flags[0] = true;
    }
    if r == P.len() && l == 1 && flags[1] == false {
        println!("ans: {}, {}", ans, P.iter().join(" "));
        flags[1] = true;
    }
    if P[l] > P[r - 1] {
        *ans += 1;
        reverse(P, l, r);
        md!("rev: {}, {}: {}", l, r, P.iter().join(" "));
    } else {
        md!("pas: {}, {}: {}", l, r, P.iter().join(" "));
    }
    if l + 1 < r {
        f(P, l, r - 1, ans, level + 1, flags);
        f(P, l + 1, r, ans, level + 1, flags);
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

// The implementations below were created using generative AI before the contest and published at
// https://github.com/mutekichi/atcoder_rust.
// These implementations may have been modified after being copied.
// FOR TEMPLATE INJECTIONS

/// Segment Tree (Point Update, Range Query)
///
/// A data structure that allows for point updates and range queries on a monoid
/// (a set with an associative binary operation and an identity element) in O(log N) time.
///
/// # Generics
/// - `T`: The type of elements in the segment tree. Must implement `Clone` and `Debug`.
/// - `F`: The type of the binary operation function. Must implement `Fn(T, T) -> T`.
///
/// # Examples
///
/// ## 1. Comprehensive Usage: Range Minimum Query (RMQ)
///
/// This example demonstrates the full API usage (initialization, query, update, get)
/// for a typical Range Minimum Query problem.
///
/// ```
/// // Assuming this struct is defined in crate::template::segment_tree
/// use atcoder_rust::template::segment_tree::SegmentTree;
///
/// fn main() {
///     let data = vec![3, 1, 4, 1, 5, 9, 2, 6];
///     let inf = std::i64::MAX;
///
///     // 1. Initialization: Create a Segment Tree for RMQ (min operation)
///     // - data: Initial array
///     // - op: Binary operation function (min)
///     // - identity: Identity element (infinity)
///     let mut st = SegmentTree::new(
///         &data,
///         |a, b| std::cmp::min(a, b),
///         inf
///     );
///
///     // 2. Query: Find the minimum in range [0, 8) -> entire array
///     assert_eq!(st.query(0, 8), 1);
///
///     // Query: Find the minimum in range [2, 5) -> sub-array [4, 1, 5]
///     assert_eq!(st.query(2, 5), 1);
///
///     // 3. Get: Retrieve the current value at a specific index
///     assert_eq!(st.get(2), 4);
///     assert_eq!(st.get(6), 2);
///
///     // 4. Update: Change the value at index 2 (was 4) to 0
///     // New state: [3, 1, 0, 1, 5, 9, 2, 6]
///     st.update(2, 0);
///
///     // Verify update with Get
///     assert_eq!(st.get(2), 0);
///
///     // Verify update with Query: Range [2, 5) is now [0, 1, 5]
///     assert_eq!(st.query(2, 5), 0);
///
///     // Verify update affects wider ranges
///     assert_eq!(st.query(0, 8), 0);
/// }
/// ```
///
/// ## 2. Initialization Patterns for Various Monoids
///
/// Below are initialization examples for different types of problems.
/// Assumes `data` is a `Vec<T>` and `SegmentTree::new(data, op, identity)` is called.
///
/// ### Range Sum Query (RSQ)
/// - Problem: Calculate the sum of elements in a range.
/// - Identity: `0`
/// ```ignore
/// let st = SegmentTree::new(&data, |a, b| a + b, 0);
/// ```
///
/// ### Range Maximum Query
/// - Problem: Find the maximum value in a range.
/// - Identity: `std::i64::MIN` (or a sufficiently small value)
/// ```ignore
/// let st = SegmentTree::new(&data, |a, b| std::cmp::max(a, b), std::i64::MIN);
/// ```
///
/// ### Range Product Query
/// - Problem: Calculate the product of elements.
/// - Identity: `1`
/// ```ignore
/// let st = SegmentTree::new(&data, |a, b| a * b, 1);
/// ```
///
/// ### Range XOR Query
/// - Problem: Calculate the bitwise XOR sum.
/// - Identity: `0`
/// ```ignore
/// let st = SegmentTree::new(&data, |a, b| a ^ b, 0);
/// ```
///
/// ### Range OR Query
/// - Problem: Calculate the bitwise OR sum.
/// - Identity: `0`
/// ```ignore
/// let st = SegmentTree::new(&data, |a, b| a | b, 0);
/// ```
///
/// ### Range AND Query
/// - Problem: Calculate the bitwise AND sum.
/// - Identity: `!0` (All bits set to 1, e.g., `std::u64::MAX`)
/// ```ignore
/// let st = SegmentTree::new(&data, |a, b| a & b, std::u64::MAX);
/// ```
///
/// ### Range GCD Query (Greatest Common Divisor)
/// - Problem: Calculate the GCD of elements.
/// - Identity: `0` (Since gcd(x, 0) = x)
/// ```ignore
/// fn gcd(a: u64, b: u64) -> u64 {
///     if b == 0 { a } else { gcd(b, a % b) }
/// }
/// let st = SegmentTree::new(&data, |a, b| gcd(a, b), 0);
/// ```
///
/// ### Range LCM Query (Least Common Multiple)
/// - Problem: Calculate the LCM of elements.
/// - Identity: `1` (Since lcm(x, 1) = x)
/// ```ignore
/// fn lcm(a: u64, b: u64) -> u64 {
///     if a == 0 || b == 0 { 0 } else { (a * b) / gcd(a, b) }
/// }
/// let st = SegmentTree::new(&data, |a, b| lcm(a, b), 1);
/// ```
///
/// ### Range Affine Transformation (Composition of Linear Functions)
/// - Problem: Combine linear functions `f(x) = ax + b`.
/// - Type: `(i64, i64)` representing `a` and `b`.
/// - Operation: Compose `f1(x) = a1*x + b1` and `f2(x) = a2*x + b2`.
///   `f2(f1(x)) = a2(a1*x + b1) + b2 = (a2*a1)x + (a2*b1 + b2)`
/// - Identity: `(1, 0)` (Identity function `f(x) = 1*x + 0`)
/// ```ignore
/// let st = SegmentTree::new(
///     &data, // Vec<(i64, i64)>
///     |f1, f2| (f2.0 * f1.0, f2.0 * f1.1 + f2.1),
///     (1, 0)
/// );
/// ```
///
/// ### Range Matrix Multiplication
/// - Problem: Product of matrices (often used for dynamic DP updates).
/// - Identity: Identity Matrix
/// ```ignore
/// // Assuming Matrix struct and matmul function are defined
/// let identity_matrix = Matrix::identity();
/// let st = SegmentTree::new(
///     &data, // Vec<Matrix>
///     |a, b| a.matmul(&b),
///     identity_matrix
/// );
/// ```
///
/// ### String Concatenation
/// - Problem: Concatenate strings.
/// - Identity: `""` (Empty string)
/// - Note: Can be slow due to memory allocation; implies monoid structure.
/// ```ignore
/// let st = SegmentTree::new(&data, |a, b| a.clone() + &b, String::new());
/// ```
#[derive(Debug, Clone)]
pub struct SegmentTree<T, F> {
    n: usize,
    size: usize,
    tree: Vec<T>,
    op: F,
    identity: T,
}

impl<T, F> SegmentTree<T, F>
where
    T: Clone + std::fmt::Debug,
    F: Fn(T, T) -> T,
{
    /// Creates a new SegmentTree from the given data.
    ///
    /// # Arguments
    /// - `data`: Initial data slice.
    /// - `op`: An associative binary operation function `f(x, y)`.
    /// - `identity`: The identity element `e` such that `f(x, e) = f(e, x) = x`.
    ///
    /// # Complexity
    /// - O(N)
    pub fn new(
        data: &[T],
        op: F,
        identity: T,
    ) -> Self {
        let n = data.len();
        let mut size = 1;
        while size < n {
            size *= 2;
        }

        // Allocate vector of size 2*size.
        // The tree is 1-indexed for implementation convenience (index 1 is the root).
        let mut tree = vec![identity.clone(); 2 * size];

        // Initialize leaves (indices size to size+n-1)
        for (i, item) in data.iter().enumerate() {
            tree[size + i] = item.clone();
        }

        // Build the tree by updating parents from leaves to root
        for i in (1..size).rev() {
            tree[i] = op(tree[2 * i].clone(), tree[2 * i + 1].clone());
        }

        SegmentTree {
            n,
            size,
            tree,
            op,
            identity,
        }
    }

    /// Updates the element at index `p` to `value`.
    ///
    /// # Arguments
    /// - `p`: Index to update (0-based).
    /// - `value`: The new value.
    ///
    /// # Panics
    /// Panics if `p` is out of bounds.
    ///
    /// # Complexity
    /// - O(log N)
    pub fn update(
        &mut self,
        p: usize,
        value: T,
    ) {
        assert!(p < self.n, "Index out of bounds");

        // Update leaf node
        let mut idx = p + self.size;
        self.tree[idx] = value;

        // Update parents up to the root
        while idx > 1 {
            idx /= 2;
            self.tree[idx] = (self.op)(
                self.tree[2 * idx].clone(),
                self.tree[2 * idx + 1].clone(),
            );
        }
    }

    /// Queries the result of the binary operation over the range `[l, r)`.
    ///
    /// # Arguments
    /// - `l`: Start index (inclusive, 0-based).
    /// - `r`: End index (exclusive, 0-based).
    ///
    /// # Returns
    /// The result of the operation over elements from index `l` to `r-1`.
    /// Returns the identity element if the range is empty.
    ///
    /// # Panics
    /// Panics if `l > r` or `r > n`.
    ///
    /// # Complexity
    /// - O(log N)
    pub fn query(
        &self,
        l: usize,
        r: usize,
    ) -> T {
        assert!(l <= r && r <= self.n, "Invalid range");

        let mut result_left = self.identity.clone();
        let mut result_right = self.identity.clone();

        let mut l = l + self.size;
        let mut r = r + self.size;

        while l < r {
            if l & 1 == 1 {
                result_left = (self.op)(result_left, self.tree[l].clone());
                l += 1;
            }
            if r & 1 == 1 {
                r -= 1;
                result_right =
                    (self.op)(self.tree[r].clone(), result_right);
            }
            l /= 2;
            r /= 2;
        }

        (self.op)(result_left, result_right)
    }

    /// Gets the current value at index `p`.
    ///
    /// # Arguments
    /// - `p`: Index (0-based).
    ///
    /// # Panics
    /// Panics if `p` is out of bounds.
    ///
    /// # Complexity
    /// - O(1)
    pub fn get(
        &self,
        p: usize,
    ) -> T {
        assert!(p < self.n, "Index out of bounds");
        self.tree[p + self.size].clone()
    }

    /// Returns the largest index `r` in `[l, n]` such that `f(op(a[l], a[l+1], ..., a[r-1]))` is true.
    ///
    /// The predicate `f` must be monotonic. That is, if `f` returns true for a range,
    /// it must also return true for any sub-range starting at `l`.
    /// Specifically, `f(e)` must be true.
    ///
    /// # Arguments
    /// * `l` - The starting index (inclusive).
    /// * `f` - A predicate function `Fn(T) -> bool`.
    ///
    /// # Returns
    /// The index `r`. The range satisfying the condition is `[l, r)`.
    /// If `l == n`, returns `n`.
    ///
    /// # Panics
    /// Panics if `l > n`.
    ///
    /// # Complexity
    /// O(log N)
    pub fn max_right<P>(
        &self,
        mut l: usize,
        f: P,
    ) -> usize
    where
        P: Fn(T) -> bool,
    {
        assert!(l <= self.n);
        assert!(f(self.identity.clone()));
        if l == self.n {
            return self.n;
        }
        l += self.size;
        let mut sm = self.identity.clone();
        loop {
            // Remove factors of 2 to move up the tree
            while l % 2 == 0 {
                l >>= 1;
            }
            if !f((self.op)(sm.clone(), self.tree[l].clone())) {
                // If condition fails, dive down to find the exact boundary
                while l < self.size {
                    l = 2 * l;
                    if f((self.op)(sm.clone(), self.tree[l].clone())) {
                        sm = (self.op)(sm, self.tree[l].clone());
                        l += 1;
                    }
                }
                return l - self.size;
            }
            sm = (self.op)(sm.clone(), self.tree[l].clone());
            l += 1;
            // Break if l is a power of 2 (reached the right edge of a subtree)
            if (l & (l.wrapping_neg())) == l {
                break;
            }
        }
        self.n
    }

    /// Returns the smallest index `l` in `[0, r]` such that `f(op(a[l], a[l+1], ..., a[r-1]))` is true.
    ///
    /// The predicate `f` must be monotonic. That is, if `f` returns true for a range `[l, r)`,
    /// it must also return true for any sub-range ending at `r`.
    /// Specifically, `f(e)` must be true.
    ///
    /// # Arguments
    /// * `r` - The ending index (exclusive).
    /// * `f` - A predicate function `Fn(T) -> bool`.
    ///
    /// # Returns
    /// The index `l`. The range satisfying the condition is `[l, r)`.
    /// If `r == 0`, returns `0`.
    ///
    /// # Panics
    /// Panics if `r > n`.
    ///
    /// # Complexity
    /// O(log N)
    pub fn min_left<P>(
        &self,
        mut r: usize,
        f: P,
    ) -> usize
    where
        P: Fn(T) -> bool,
    {
        assert!(r <= self.n);
        assert!(f(self.identity.clone()));
        if r == 0 {
            return 0;
        }
        r += self.size;
        let mut sm = self.identity.clone();
        loop {
            r -= 1;
            while r > 1 && (r % 2 == 1) {
                r >>= 1;
            }
            if !f((self.op)(self.tree[r].clone(), sm.clone())) {
                while r < self.size {
                    r = 2 * r + 1;
                    if f((self.op)(self.tree[r].clone(), sm.clone())) {
                        sm = (self.op)(self.tree[r].clone(), sm.clone());
                        r -= 1;
                    }
                }
                return r + 1 - self.size;
            }
            sm = (self.op)(self.tree[r].clone(), sm.clone());
            if (r & (r.wrapping_neg())) == r {
                break;
            }
        }
        0
    }
}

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

    pub fn val(&self) -> u64 {
        self.val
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
