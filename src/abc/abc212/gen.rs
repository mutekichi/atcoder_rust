#![allow(unused_imports)]
#![allow(unused_macros)]
#![allow(dead_code)]
#![allow(non_snake_case)]

use std::collections::BTreeSet;

use rand::{
    RngExt, SeedableRng,
    rngs::StdRng,
    seq::{IndexedRandom, SliceRandom},
};

#[allow(unused_variables, unused_mut)]
fn main() {
    let mut rng = rand::rng();

    let n = 4;
    let m = 8;
    let max_time = 10;
    let q = 10;

    println!("{} {} {}", n, m, q);

    let mut used_time = BTreeSet::new();
    let AB = (1..=n).collect::<Vec<usize>>();
    let times = (1..=max_time).collect::<Vec<usize>>();
    for _ in 0..m {
        let mut xs: Vec<_> = AB.sample(&mut rng, 2).copied().collect();
        let mut ts: Vec<_> = times.sample(&mut rng, 2).copied().collect();
        loop {
            ts.sort();
            if used_time.contains(&ts[0]) {
                ts = times.sample(&mut rng, 2).copied().collect();
            } else {
                used_time.insert(ts[0]);
                break;
            }
        }

        println!("{} {} {} {}", xs[0], xs[1], ts[0], ts[1]);
    }

    for _ in 0..q {
        let times = (1..=max_time + 2).collect::<Vec<usize>>();
        let mut ts: Vec<_> = times.sample(&mut rng, 2).copied().collect();
        ts.sort();
        let y = rng.random_range(1..=n);
        println!("{} {} {}", ts[0], y, ts[1]);
    }

    // ===== 乱数生成のサンプル (rand 0.10) =====
    // 説明は行コメント、コード例はブロックコメントで記載。
    // 必要なコードをコピーするか、囲んでいる /* と */ を削除して使う。
    // 範囲は空にしないこと。添字や区間の生成には n > 0 が必要。

    // --- 整数 ---
    // random_range の ..= は両端を含み、.. は右端を含まない。
    /*
    let x: i64 = rng.random_range(-10..=10);
    let i: usize = rng.random_range(0..n);
    */

    // --- 浮動小数 ---
    // random::<f64>() は 0.0 以上 1.0 未満。
    /*
    let x: f64 = rng.random();
    let y: f64 = rng.random_range(-1.0..1.0);
    */

    // --- 真偽値・確率 ---
    // 順に、等確率、確率 0.3、確率 1/3 で true。
    /*
    let b: bool = rng.random();
    let b = rng.random_bool(0.3);
    let b = rng.random_ratio(1, 3);
    */

    // --- seed 固定 ---
    // main 冒頭の rng 初期化を下記に置き換える。
    // 同じ seed で同じ乱数列を再現できる (同じ rand バージョン内)。
    /*
    let mut rng = StdRng::seed_from_u64(42);
    */

    // --- 順列・重複なしの整数列 ---
    // 1..=n の順列を作り、先頭 k 個を残すと重複なしの抽出になる。
    /*
    let mut p: Vec<usize> = (1..=n).collect();
    p.shuffle(&mut rng);
    let k = rng.random_range(0..=n);
    p.truncate(k);
    */

    // --- 要素の選択 ---
    // choose は空なら None。sample は位置を重複なしで選ぶ。
    // 元の配列に同じ値が複数ある場合、選ばれる値は重複しうる。
    /*
    let values = [1, 10, 100];
    let x = *values.choose(&mut rng).unwrap();
    let xs: Vec<_> = values.sample(&mut rng, 2).copied().collect();
    */

    // --- ランダムな文字列 ---
    // 英小文字からなる長さ n の文字列。
    /*
    let s: String = (0..n)
        .map(|_| rng.random_range(b'a'..=b'z') as char)
        .collect();
    */

    // --- 区間 [l, r] ---
    // 0 <= l <= r < n。区間全体からの一様抽出ではない。
    /*
    let l = rng.random_range(0..n);
    let r = rng.random_range(l..n);
    */

    // --- 木 ---
    // 各頂点 v を、それより前の頂点につなぐ。木全体の一様分布ではない。
    /*
    let edges: Vec<(usize, usize)> = (2..=n)
        .map(|v| (rng.random_range(1..v), v))
        .collect();
    for (u, v) in edges {
        println!("{u} {v}");
    }
    */

    // --- グリッド ---
    // H x W のグリッド。各マスが壁になる確率は 0.3。
    /*
    let (h, w) = (5, 5);
    for _ in 0..h {
        let row: String = (0..w)
            .map(|_| if rng.random_bool(0.3) { '#' } else { '.' })
            .collect();
        println!("{row}");
    }
    */
}

// デバッグ時のみ標準エラーへ出力する。例: md!(n, m);
// release ビルドでは出力せず、引数も評価しない。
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
