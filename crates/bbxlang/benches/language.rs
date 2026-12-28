//! `cargo bench`: speed of the language: parse, tools and the view tree.

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use serde_json::{Value, json};
use std::hint::black_box;

fn post() -> String {
    let paragraph = "[b]Hello[/b] [i]world[/i], visit [url=https://example.com]the docs[/url].\n\
        [quote=Ada]Quoted [u]text[/u][/quote]\n[list][*] one [*] two [*] three[/list]\n";
    paragraph.repeat(100)
}

fn template() -> (String, Value) {
    let source = "[grid cols=3][each {{products}} as=p]\
        [card title={{p.name}} footer=\"{{p.price}} €\"]{{p.description}}\
        [if {{p.stock > 0}}][button action=cart.add value={{p.id}}]Add[/button][else][badge=error]Sold out[/badge][/if]\
        [/card][/each][/grid]"
        .to_owned();
    let products: Vec<Value> = (0..100)
        .map(|i| json!({ "id": i, "name": format!("Product {i}"), "price": i, "stock": i % 3, "description": "A <b>fine</b> product" }))
        .collect();
    (source, json!({ "products": products }))
}

fn bench(c: &mut Criterion) {
    let post = post();
    let mut group = c.benchmark_group("classic post");
    group.throughput(Throughput::Bytes(post.len() as u64));
    group.bench_function("parse", |b| b.iter(|| bbxlang::parse(black_box(&post))));
    group.bench_function("lint", |b| {
        b.iter(|| bbxlang::lint(black_box(&post), &bbxlang::LintOptions::default()));
    });
    group.bench_function("format", |b| b.iter(|| bbxlang::format(black_box(&post))));
    group.finish();

    let (source, data) = template();
    let compiled = bbxlang::compile(&source).unwrap();
    let mut group = c.benchmark_group("template, 100 products");
    group.bench_function("compile (language)", |b| {
        b.iter(|| bbxlang::compile(black_box(&source)));
    });
    group.bench_function("render_tree compiled", |b| {
        b.iter(|| compiled.render_tree(black_box(&data)));
    });
    group.finish();
}

criterion_group!(benches, bench);
criterion_main!(benches);
