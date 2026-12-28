//! `cargo bench`: compile and render HTML.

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

const COMPONENT: &str = "[component name=product-card][prop name=p type=any]\
    [card title={{p.name}} footer=\"{{p.price}} €\"]{{p.description}}\
    [if {{p.stock > 0}}][button action=cart.add value={{p.id}}]Add[/button][else][badge=error]Sold out[/badge][/if]\
    [/card][/component]\
    [grid cols=3][each {{products}} as=p][product-card p={{p}}][/each][/grid]";

fn bench(c: &mut Criterion) {
    let post = post();
    let mut group = c.benchmark_group("classic post");
    group.throughput(Throughput::Bytes(post.len() as u64));
    group.bench_function("render (parse + compile + render)", |b| {
        b.iter(|| bbxlang_html::render(black_box(&post), &Value::Null));
    });
    group.finish();

    let (source, data) = template();
    let compiled = bbxlang_html::compile(&source).unwrap();
    let mut group = c.benchmark_group("template, 100 products");
    group.bench_function("compile", |b| b.iter(|| bbxlang_html::compile(black_box(&source))));
    group.bench_function("render compiled", |b| b.iter(|| compiled.render(black_box(&data))));
    // The same cards, as a user component.
    let with_component = bbxlang_html::compile(COMPONENT).unwrap();
    assert_eq!(with_component.render(&data), compiled.render(&data));
    group.bench_function("render compiled, user component", |b| {
        b.iter(|| with_component.render(black_box(&data)));
    });
    group.finish();
}

criterion_group!(benches, bench);
criterion_main!(benches);
