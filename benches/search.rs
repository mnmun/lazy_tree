use std::{hint::black_box, ops::Deref, sync::Arc};

use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use lazy_tree::{Tree, async_trait, node, tree::Search};

#[derive(Debug, Clone, PartialEq, Eq)]
struct Bundle {
    content: String,

    source: Arc<Vec<Option<String>>>,
    left_child_index: usize,
}

impl Deref for Bundle {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.content
    }
}

impl Bundle {
    fn new(
        content: String,
        source: impl Into<Arc<Vec<Option<String>>>>,
        left_child_index: usize,
    ) -> Self {
        Self {
            content,

            source: source.into(),
            left_child_index,
        }
    }
}

fn binary_tree(depth: usize) -> Tree<Bundle, ()> {
    let mut source = vec![Some("ROOT".to_string())];
    let mut level = vec!["".to_string()];

    for _ in 0..depth {
        let mut next_level = Vec::with_capacity(level.len() * 2);

        for path in level {
            let left = format!("{path}L");
            let right = format!("{path}R");

            source.push(Some(left.clone()));
            source.push(Some(right.clone()));

            next_level.push(left);
            next_level.push(right);
        }

        level = next_level;
    }

    struct Callbacks;

    #[async_trait]
    impl node::Callbacks<Bundle, ()> for Callbacks {
        async fn total(&self, parent: &mut Bundle) -> Result<usize, ()> {
            let mut total = 0;

            if let Some(Some(_)) = parent.source.get(parent.left_child_index) {
                total += 1;
            }

            if let Some(Some(_)) =
                parent.source.get(parent.left_child_index + 1)
            {
                total += 1;
            }

            Ok(total)
        }

        async fn query(
            &self,
            parent: &mut Bundle,
            index: usize,
        ) -> Result<node::Builder<Bundle, ()>, ()> {
            let bundle = match (
                parent
                    .source
                    .get(parent.left_child_index)
                    .cloned()
                    .flatten(),
                parent
                    .source
                    .get(parent.left_child_index + 1)
                    .cloned()
                    .flatten(),
            ) {
                (Some(left), _) if index == 0 => Bundle::new(
                    left,
                    parent.source.clone(),
                    parent.left_child_index * 2 + 1,
                ),
                (None, Some(right)) if index == 0 => Bundle::new(
                    right,
                    parent.source.clone(),
                    (parent.left_child_index + 1) * 2 + 1,
                ),
                (Some(_), Some(right)) if index == 1 => Bundle::new(
                    right,
                    parent.source.clone(),
                    (parent.left_child_index + 1) * 2 + 1,
                ),
                _ => unreachable!(),
            };

            Ok(node::Builder::new(bundle, Callbacks))
        }
    }

    if source.is_empty() {
        panic!("Source is empty");
    }

    if source[0].is_none() {
        panic!("Root is None");
    }

    Tree::new(node::Builder::new(
        Bundle::new(source[0].as_ref().unwrap().clone(), source, 1),
        Callbacks,
    ))
}

fn bench_bfs(c: &mut Criterion) {
    let mut group = c.benchmark_group("bfs");

    for &threads in &[1, 2, 3, 4, 5] {
        for &depth in &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10] {
            let tree = binary_tree(depth);

            group.bench_with_input(
                BenchmarkId::new(threads.to_string(), depth),
                &threads,
                |b, &threads| {
                    b.iter(|| {
                        let _ = black_box(
                            tree.bfs(Search::new(threads, |_| false)),
                        );
                    })
                },
            );
        }
    }

    group.finish();
}

fn bench_dfs(c: &mut Criterion) {
    let mut group = c.benchmark_group("dfs");

    for &threads in &[1, 2, 3, 4, 5] {
        for &depth in &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10] {
            let tree = binary_tree(depth);

            group.bench_with_input(
                BenchmarkId::new(threads.to_string(), depth),
                &threads,
                |b, &threads| {
                    b.iter(|| {
                        let _ = black_box(
                            tree.dfs(Search::new(threads, |_| false)),
                        );
                    })
                },
            );
        }
    }

    group.finish();
}

criterion_group!(benches, bench_bfs, bench_dfs);
criterion_main!(benches);
