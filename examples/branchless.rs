use std::time::Duration;
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};
use harmful::format::number;

type UInteger = u64;

struct Bar {
    b: bool,
    x: UInteger,
}

impl Bar {
    fn new(b: bool, x: UInteger) -> Self {
        Self { b, x }
    }
}

#[inline]
fn sum_a(data: &[Bar]) -> UInteger {
    let mut sum = 0;
    
    for it in data {
        sum += it.x * (it.b as UInteger);
    }
    
    sum
}

#[inline]
fn sum_b(data: &[Bar]) -> UInteger {
    let mut sum = 0;

    for it in data {
        if it.b { sum += it.x }
    }

    sum
}

#[inline]
fn sum_c(data: &[Bar]) -> UInteger {
    data.par_iter().filter(|&o| o.b).map(|o| o.x).sum()
}

#[inline]
fn sum_d(data: &[Bar]) -> UInteger {
    data.iter().filter(|&o| o.b).map(|o| o.x).sum()
}

#[inline]
fn sum_e(data: &[Bar]) -> UInteger {
    let mut sum = 0;

    for it in data {
        sum = if it.b { sum + it.x } else { sum }
    }

    sum
}

#[inline(always)]
fn execute(
    functor: fn(&[Bar]) -> UInteger, 
    buffer: &[Bar]
) {
    let _ = std::hint::black_box(functor(buffer));
}

fn benchmark<const WARMUP: usize, const RUN: usize>(
    functor: fn(&[Bar]) -> UInteger,
    buffer: &[Bar],
) -> Duration {
    for _ in 0..WARMUP { execute(functor, buffer); }

    let start = std::time::Instant::now();
    for _ in 0..RUN { execute(functor, buffer); }
    let duration = start.elapsed();
    
    duration / RUN as u32
}

fn init_buffer<const QUANTITY: usize>(
    strategy: fn() -> bool,
    work: fn(UInteger) -> UInteger
) -> Vec<Bar> {
    (0..QUANTITY)
        .map(|counter| Bar::new(strategy(), work(counter as UInteger)))
        .collect()
}

const QUANTITY: usize = 100_000_000;
const WARMUP: usize = 5;
const RUN: usize = 5;

type Functor = fn(&[Bar]) -> UInteger;
type Record = (&'static str, Duration);

fn main() {
    let buffer = init_buffer::<QUANTITY>(
        || rand::random_bool(0.5), 
        |number| number * 2
    );

    let mut records: Vec<Record> = [
        (sum_a as Functor, "sum_a"),
        (sum_b as Functor, "sum_b"),
        (sum_c as Functor, "sum_c"),
        (sum_d as Functor, "sum_d"),
        (sum_e as Functor, "sum_e"),
    ].into_iter().map(|(functor, name)| {
        let time = benchmark::<WARMUP, RUN>(functor, &buffer);
        (name, time)
    }).collect();

    records.sort_by(|(_, a), (_, b)| a.cmp(&b));

    for (counter, (name, time)) in records.into_iter().enumerate() {
        println!("{}. {}: {} ns", (counter + 1), name, number(time.as_nanos(), ","));
    }
}
