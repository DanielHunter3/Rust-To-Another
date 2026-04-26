mod format;

use std::time::Duration;
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};
use format::number;

struct S {
    b: bool,
    x: u128,
}

impl S {
    fn new(b: bool, x: u128) -> Self {
        S { b, x }
    }
}

#[inline]
fn sum_a(data: &[S]) -> u128 {
    let mut sum: u128 = 0;
    
    for it in data {
        sum += it.x * (it.b as u128);
    }
    
    sum
}

#[inline]
fn sum_b(data: &[S]) -> u128 {
    let mut sum: u128 = 0;

    for it in data {
        if it.b { sum += it.x }
    }

    sum
}

#[inline]
fn sum_c(data: &[S]) -> u128 {
    data.par_iter().filter(|&o| o.b).map(|o| o.x).sum()
}

#[inline]
fn sum_d(data: &[S]) -> u128 {
    data.iter().filter(|&o| o.b).map(|o| o.x).sum()
}

#[inline(always)]
fn clojure(
    functor: fn(&[S]) -> u128, 
    buffer: &[S]
) {
    let _ = std::hint::black_box(functor(buffer));
}

fn benchmark<const WARMUP: usize, const RUN: usize>(
    functor: fn(&[S]) -> u128,
    buffer: &[S],
) -> Duration {
    for _ in 0..WARMUP { clojure(functor, buffer); }

    let start = std::time::Instant::now();
    for _ in 0..RUN { clojure(functor, buffer); }
    let duration = start.elapsed();
    
    duration / RUN as u32
}

fn init_buf<const QUANTITY: usize>(
    strategy: fn() -> bool,
    work: fn(u128) -> u128
) -> Vec<S> {
    (0..QUANTITY)
        .map(|counter| S::new(strategy(), work(counter as u128)))
        .collect()
}

const QUANTITY: usize = 100_000_000;
const WARMUP: usize = 5;
const RUN: usize = 5;

type Functor = fn(&[S]) -> u128;
type Record = (&'static str, Duration);

fn main() {
    let buffer = init_buf::<QUANTITY>(
        || rand::random_bool(0.5), 
        |number| number * 2
    );

    let mut records: Vec<Record> = vec![
        (sum_a as Functor, "sum_a"),
        (sum_b as Functor, "sum_b"),
        (sum_c as Functor, "sum_c"),
        (sum_d as Functor, "sum_d"),
    ].into_iter().map(|(functor, name)| {
        let time = benchmark::<WARMUP, RUN>(functor, &buffer);
        (name, time)
    }).collect();

    records.sort_by(
        |(_, a), (_, b)| b.cmp(&a)
    );

    let output = |lambda: fn(Record), optional: &'static str| {
        records.iter().for_each(|argument: &Record| lambda(*argument));
        println!("{}", optional)
    };

    output(|(name, _)| print!("{} > ", name), "0");
    output(|(_, time)| print!("{} ns > ", number(time.as_nanos(), ",")), "0 ns");
}
