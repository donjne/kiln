use std::hint::black_box;
use criterion::{criterion_group, criterion_main, Criterion};
use kiln::{Tokenizer, Parser, TruthTable, QuineMcCluskey, KarnaughMapMinimizer};

fn benchmark_parsing(c: &mut Criterion) {
    let expressions = vec![
        "A & B",
        "A | B | C",
        "(A & B) | (C & D)",
        "A & B & C & D | !A & !B & !C & !D",
        "((A & B) | (C & D)) & ((E & F) | (G & H))",
    ];

    c.bench_function("expression_parsing", |b| {
        b.iter(|| {
            for expr in &expressions {
                let tokens = Tokenizer::new(expr.to_string()).tokenize().unwrap();
                let _parsed = Parser::new(tokens, expr.to_string()).parse().unwrap();
            }
        })
    });
}

fn benchmark_truth_table_generation(c: &mut Criterion) {
    let expressions = vec![
        "A & B",
        "A | B | C",
        "(A & B) | (C & D)",
        "A & B & C & D",
    ];

    c.bench_function("truth_table_generation", |b| {
        b.iter(|| {
            for expr_str in &expressions {
                let tokens = Tokenizer::new(expr_str.to_string()).tokenize().unwrap();
                let expr = Parser::new(tokens, expr_str.to_string()).parse().unwrap();
                let _table = TruthTable::from_expression(black_box(&expr)).unwrap();
            }
        })
    });
}

fn benchmark_minimization(c: &mut Criterion) {
    let expr_str = "(A & B & C) | (A & B & !C) | (A & !B & C)";
    let tokens = Tokenizer::new(expr_str.to_string()).tokenize().unwrap();
    let expr = Parser::new(tokens, expr_str.to_string()).parse().unwrap();

    c.bench_function("quine_mccluskey_minimization", |b| {
        b.iter(|| {
            let qm = QuineMcCluskey::default();
            let _result = qm.minimize(black_box(&expr)).unwrap();
        })
    });

    c.bench_function("karnaugh_map_minimization", |b| {
        b.iter(|| {
            let kmap = KarnaughMapMinimizer::default();
            let _result = kmap.minimize(black_box(&expr)).unwrap();
        })
    });
}

criterion_group!(benches, benchmark_parsing, benchmark_truth_table_generation, benchmark_minimization);
criterion_main!(benches);