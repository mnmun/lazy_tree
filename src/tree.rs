//! # [`Tree`] of lazily-created [`nodes`]
//!
//! ![](https://github.com/mnmun/images/blob/main/tree.png?raw=true)
//!
//! Defines a [`tree`] - a wrapper around a [`NonNull`] pointer to the `root`
//! [`node`] with the ability to [create] [`cursors`] for traversing
//! hierarchical structure of lazily-created [`nodes`].
//!
//! ---
//!
//! See the [`crate`] documentation for more information.
//!
//! [`node`]: crate::Node
//! [`nodes`]: crate::Node
//! [`tree`]: crate::Tree
//! [`NonNull`]: std::ptr::NonNull
//! [create]: crate::Tree::cursor()
//! [`cursors`]: crate::Cursor
use std::{fmt, thread};

use tokio::sync::mpsc;

use crate::{
    Cursor, Node,
    node::{self, Link, drop_link},
};

#[cfg(any(test, feature = "search"))]
use std::{
    marker::PhantomData,
    sync::atomic::{AtomicUsize, Ordering},
};

#[cfg(any(test, feature = "search"))]
use getset::{Getters, MutGetters};

#[cfg(any(test, feature = "search"))]
use crate::{
    cursor::{Direction, Target},
    utils::AddItem,
};

/// # Counts live [`nodes`]
///
/// The counter is incremented when a [`node`] is created using the
/// [`Builder::build()`] method and decremented when a [`node`] is deleted via
/// the [`Node::drop()`] method. The [`Tree::drop()`] method verifies that the
/// counter is equal to zero after the [`tree's`] `root` [`node`] has been
/// deleted; a non-zero counter value indicates a memory leak - meaning some
/// [`nodes`] were not properly removed.
///
/// ---
///
/// See the [`node`] documentation for more information.
///
/// [`node`]: crate::Node
/// [`nodes`]: crate::Node
/// [`Builder::build()`]: crate::node::Builder::build()
/// [`Node::drop()`]: crate::Node::drop()
/// [`tree`]: crate::Tree
/// [`tree's`]: crate::Tree
/// [`Tree::drop()`]: crate::Tree::drop()
#[cfg(test)]
pub(crate) static NODES_ALIVE: AtomicUsize = AtomicUsize::new(0);

/// # Asynchronous task kinds
///
/// See the [`Tree::new()`] method documentation for more information.
pub(crate) enum Cleaning<Value, Error> {
    Park {
        link: Link<Value, Error>,
        path: Vec<usize>,
    },
    Drop(Link<Value, Error>),
    Close,
}

/// # `Search` config
///
/// ![](https://github.com/mnmun/images/blob/main/magnifying_glass.png?raw=true)
///
/// Sets the search parameters for the [`bfs()`] and [`dfs()`] functions.
///
/// ## Creation
///
/// Can be created using the [`Search::new()`] method, which takes the
/// [`threads`] and [`pattern`] arguments:
///
/// ```rust
/// # struct Value {
/// #     content: String,
/// # }
/// use lazy_tree::tree::Search;
///
/// let config: Search<Value, _> = Search::new(1, |value: &Value| {
///     value.content == "foo"
/// })
/// .with_ignore([[0, 0]])
/// .with_fast_exit(true);
/// ```
///
/// ## Mandatory attributes
///
/// - [`threads`] - the number of worker `threads`; each `thread` runs one
///   [`cursor`];
/// - [`pattern`] - a search predicate that returns `true` for a matching
///   [`node`].
///
/// ## Optional attributes
///
/// - [`ignore`] - [`paths`] in the [`tree`] that are skipped during the search;
///   if not specified, an empty array is used;
/// - [`fast_exit`] - stops the search after the first matching [`node`] is
///   found; if not specified, defaults to `false`.
///
/// ---
///
/// See the [`bfs()`] and [`dfs()`] documentation for more information.
///
/// [`bfs()`]: crate::Tree::bfs()
/// [`dfs()`]: crate::Tree::dfs()
/// [`threads`]: crate::tree::Search::threads()
/// [`pattern`]: crate::tree::Search::pattern()
/// [`cursor`]: crate::Cursor
/// [`node`]: crate::Node
/// [`ignore`]: crate::tree::Search::ignore()
/// [`paths`]: crate::Cursor::path()
/// [`tree`]: crate::Tree
/// [`fast_exit`]: crate::tree::Search::fast_exit()
#[cfg(any(test, feature = "search"))]
#[cfg_attr(docsrs, doc(cfg(feature = "search")))]
#[derive(Debug, Getters, MutGetters)]
#[getset(get = "pub", get_mut = "pub")]
pub struct Search<Value, Query>
where
    Query: Fn(&Value) -> bool + Sync,
{
    /// # Number of worker `threads`
    ///
    /// Each `thread` runs one [`cursor`].
    ///
    /// ---
    ///
    /// See the [`search`] documentation for more information.
    ///
    /// [`search`]: crate::tree::Search
    /// [`cursor`]: crate::Cursor
    pub(crate) threads: usize,

    /// # [`Paths`] in the [`tree`] that are skipped during the search
    ///
    /// If not specified, an empty array is used.
    ///
    /// ---
    ///
    /// See the [`search`] documentation for more information.
    ///
    /// [`search`]: crate::tree::Search
    /// [`Paths`]: crate::Cursor::path()
    /// [`tree`]: crate::Tree
    pub(crate) ignore: Box<[Box<[usize]>]>,

    /// # Stops the search after the first matching [`node`] is found
    ///
    /// If not specified, defaults to `false`.
    ///
    /// ---
    ///
    /// See the [`search`] documentation for more information.
    ///
    /// [`search`]: crate::tree::Search
    /// [`node`]: crate::Node
    pub(crate) fast_exit: bool,

    /// # Search predicate that returns `true` for a matching [`node`]
    ///
    /// See the [`search`] documentation for more information.
    ///
    /// [`search`]: crate::tree::Search
    /// [`node`]: crate::Node
    pub(crate) pattern: Query,

    #[getset(skip)]
    _value: PhantomData<Value>,
}

#[cfg(any(test, feature = "search"))]
#[cfg_attr(docsrs, doc(cfg(feature = "search")))]
impl<Value, Query> Search<Value, Query>
where
    Query: Fn(&Value) -> bool + Sync,
{
    /// # Creates a [`search`] config for [`bfs()`] and [`dfs()`] functions
    ///
    /// Accepts the following arguments:
    ///
    /// - [`threads`] - the number of worker `threads`; each `thread` runs one
    ///   [`cursor`];
    /// - [`pattern`] - a search predicate that returns `true` for a matching
    ///   [`node`].
    ///
    /// ---
    ///
    /// See the [`search`] documentation for more information.
    ///
    /// [`search`]: crate::tree::Search
    /// [`bfs()`]: crate::Tree::bfs()
    /// [`dfs()`]: crate::Tree::dfs()
    /// [`threads`]: crate::tree::Search::threads()
    /// [`cursor`]: crate::Cursor
    /// [`pattern`]: crate::tree::Search::pattern()
    /// [`node`]: crate::Node
    pub fn new(threads: usize, pattern: Query) -> Self {
        Self {
            threads: threads.max(1),
            ignore: Box::default(),
            fast_exit: false,
            pattern,

            _value: PhantomData,
        }
    }

    /// # [`Paths`] in the [`tree`] that are skipped during the search
    ///
    /// If not specified, an empty array is used.
    ///
    /// ---
    ///
    /// See the [`search`] documentation for more information.
    ///
    /// [`search`]: crate::tree::Search
    /// [`Paths`]: crate::Cursor::path()
    /// [`tree`]: crate::Tree
    pub fn set_ignore<T>(&mut self, value: T) -> &mut Self
    where
        T: IntoIterator,
        T::Item: Into<Box<[usize]>>,
    {
        self.ignore = value
            .into_iter()
            .map(Into::into)
            .collect::<Vec<_>>()
            .into_boxed_slice();
        self
    }

    /// # Stops the search after the first matching [`node`] is found
    ///
    /// If not specified, defaults to `false`.
    ///
    /// ---
    ///
    /// See the [`search`] documentation for more information.
    ///
    /// [`search`]: crate::tree::Search
    /// [`node`]: crate::Node
    pub fn set_fast_exit(&mut self, value: bool) -> &mut Self {
        self.fast_exit = value;
        self
    }

    /// # [`Paths`] in the [`tree`] that are skipped during the search
    ///
    /// If not specified, an empty array is used.
    ///
    /// ---
    ///
    /// See the [`search`] documentation for more information.
    ///
    /// [`search`]: crate::tree::Search
    /// [`Paths`]: crate::Cursor::path()
    /// [`tree`]: crate::Tree
    #[must_use = "method returns the modified value"]
    pub fn with_ignore<T>(mut self, value: T) -> Self
    where
        T: IntoIterator,
        T::Item: Into<Box<[usize]>>,
    {
        self.ignore = value
            .into_iter()
            .map(Into::into)
            .collect::<Vec<_>>()
            .into_boxed_slice();
        self
    }

    /// # Stops the search after the first matching [`node`] is found
    ///
    /// If not specified, defaults to `false`.
    ///
    /// ---
    ///
    /// See the [`search`] documentation for more information.
    ///
    /// [`search`]: crate::tree::Search
    /// [`node`]: crate::Node
    #[must_use = "method returns the modified value"]
    pub fn with_fast_exit(mut self, value: bool) -> Self {
        self.fast_exit = value;
        self
    }
}

/// # `Tree` of lazily-created [`nodes`]
///
/// ![](https://github.com/mnmun/images/blob/main/tree.png?raw=true)
///
/// Holds a [`NonNull`] pointer to the `root` [`node`] and provides a
/// [`cursor()`] method for creating new [`cursors`].
///
/// ## Creation
///
/// Can be created using the [`Tree::new()`] method, which takes the `root`
/// [`node`] [`builder`] as an argument.
///
/// ## Traversing
///
/// Traversing a `tree` of lazily-created [`nodes`] is performed using
/// [`cursors`], which move between [`nodes`] and trigger the [creation] and
/// deletion of `tree` [`nodes`]. A [`cursor`] provides access to the [`value`]
/// stored in the [`node`] it currently points to.
///
/// `Tree` may have multiple [`cursors`] at the same time, pointing to
/// different [`nodes`] and moving independently of each other. Each [`cursor`]
/// remains borrowed from its `tree` and cannot outlive it.
///
/// ## Searching
///
/// The `search` feature provides two functions for searching a `tree` of
/// lazily-created [`nodes`]:
///
/// - [`bfs()`] - breadth-first search;
/// - [`dfs()`] - depth-first search.
///
/// ---
///
/// See the [`module`] documentation for more information.
///
/// [`module`]: crate::tree
/// [`node`]: crate::Node
/// [`nodes`]: crate::Node
/// [`cursor()`]: crate::Tree::cursor()
/// [`cursor`]: crate::Cursor
/// [`cursors`]: crate::Cursor
/// [`Cursors`]: crate::Cursor
/// [`value`]: crate::Node::value()
/// [`Tree::new()`]: crate::Tree::new()
/// [`builder`]: crate::node::Builder
/// [creation]: crate::node::Callbacks::query
/// [`Sync`]: std::marker::Sync
/// [`Send`]: std::marker::Send
/// [`NonNull`]: std::ptr::NonNull
/// [`bfs()`]: crate::Tree::bfs()
/// [`dfs()`]: crate::Tree::dfs()
pub struct Tree<Value, Error> {
    /// # [`Link`] to the `root` [`node`]
    ///
    /// See the [`tree`] documentation for more information.
    ///
    /// [`Link`]: crate::node::Link
    /// [`node`]: crate::Node
    /// [`tree`]: crate::Tree
    pub(crate) root: Link<Value, Error>,

    /// # Communication channel with an asynchronous task for deleting the `root` [`node`]
    ///
    /// On [`tree`] `drop`, it sends a [`link`] to the `root` [`node`] for
    /// deleting to the channel.
    ///
    /// ---
    ///
    /// See the [`tree`] documentation for more information.
    ///
    /// [`tree`]: crate::Tree
    /// [`link`]: crate::node::Link
    /// [`node`]: crate::Node
    cleaning: mpsc::UnboundedSender<Cleaning<Value, Error>>,
}

impl<Value, Error> fmt::Debug for Tree<Value, Error> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Tree")
            .field("root", &self.root)
            .finish_non_exhaustive()
    }
}

impl<'tree, Value, Error> Tree<Value, Error>
where
    Value: Send + 'static,
    Error: Send + 'static,
{
    /// # Creates a [`tree`] based on a `root` [`node`] [`builder`]
    ///
    /// See the [`tree`] documentation for more information.
    ///
    /// [`tree`]: crate::Tree
    /// [`node`]: crate::Node
    /// [`builder`]: crate::node::Builder
    pub fn new(builder: impl Into<node::Builder<Value, Error>>) -> Self {
        let (cleaning, mut receiver) =
            mpsc::unbounded_channel::<Cleaning<Value, Error>>();

        thread::spawn(move || {
            futures_lite::future::block_on(async move {
                while let Some(message) = receiver.recv().await {
                    match message {
                        Cleaning::Park { mut link, mut path } => {
                            while let Some(parent) =
                                Node::from_link(link).parent
                            {
                                Node::from_link(link).leave().await;
                                link = parent;
                                Node::from_link(link)
                                    .cleanup(path.pop().unwrap())
                                    .await;
                            }

                            Node::from_link(link).leave().await;
                        }
                        Cleaning::Drop(link) => {
                            drop_link(link).await;
                        }
                        Cleaning::Close => break,
                    }
                }

                #[cfg(test)]
                {
                    let remaining = NODES_ALIVE.load(Ordering::Acquire);

                    if remaining != 0 {
                        panic!(
                            "Memory leak! {remaining} nodes are still alive"
                        );
                    }
                }
            })
        });

        Self {
            root: builder.into().build(),
            cleaning,
        }
    }

    /// # Creates a [`cursor`] at the [`tree`] `root` [`node`]
    ///
    /// The returned [`cursor`] is positioned at the `root` [`node`] with
    /// [`path`] set to `[0]`.
    ///
    /// ---
    ///
    /// See the [`tree`] documentation for more information.
    ///
    /// [`cursor`]: crate::Cursor
    /// [`tree`]: crate::Tree
    /// [`node`]: crate::Node
    /// [`path`]: crate::Cursor::path()
    pub async fn cursor(
        &'tree self,
    ) -> Result<Cursor<'tree, Value, Error>, Error> {
        Cursor::new(self.root, vec![0], self.cleaning.clone()).await
    }
}

#[cfg(any(test, feature = "search"))]
#[cfg_attr(docsrs, doc(cfg(feature = "search")))]
impl<Value, Error> Tree<Value, Error>
where
    Value: Sync + Send + 'static,
    Error: Sync + Send + 'static,
{
    /// # Depth-first search
    ///
    /// Returns the [`paths`] to all [`nodes`] for which the [`pattern`]
    /// predicate returned `true`.
    ///
    /// Keep in mind that the [`paths`] in the returned array are in random
    /// order.
    ///
    /// ## [`Nodes`] visiting order
    ///
    /// The [`cursor`] descends along the current branch to a leaf [`node`],
    /// adding the sibling [`nodes`] of each visited [`node`] to the queue along
    /// the way:
    ///
    /// ```plain
    ///                1
    ///        ┌───────┴───────┐
    ///        2               5
    ///    ┌───┴───┐       ┌───┴───┐
    ///    3       8       6       11
    ///  ┌─┴─┐   ┌─┴─┐   ┌─┴─┐   ┌─┴─┐
    ///  4   10  9   14  7   13  12  15
    /// ```
    ///
    /// ## [`Node`] queue
    ///
    /// It is important to note that [`bfs()`] and `dfs()` functions use an
    /// [unbounded queue] to store [`nodes`] when searching. This difference
    /// affects the execution time, as well as the memory consumption required
    /// to store [`nodes`] in the queue. Read more about this [here].
    ///
    /// ---
    ///
    /// See the [`tree`] documentation for more information.
    ///
    /// [`tree`]: crate::Tree
    /// [`paths`]: crate::Cursor::path()
    /// [`node`]: crate::Node
    /// [`Node`]: crate::Node
    /// [`nodes`]: crate::Node
    /// [`Nodes`]: crate::Node
    /// [`pattern`]: crate::tree::Search::pattern()
    /// [`cursor`]: crate::Cursor
    /// [`bfs()`]: crate::Tree::bfs()
    /// [unbounded queue]: flume::unbounded()
    /// [here]: https://github.com/mnmun/lazy_tree/tree/main/benches/README.md
    pub fn dfs<Query>(
        &self,
        search: Search<Value, Query>,
    ) -> Result<Box<[Box<[usize]>]>, Error>
    where
        Query: Fn(&Value) -> bool + Sync,
    {
        #[derive(Debug)]
        enum Task {
            Path(Vec<usize>),
            Stop,
        }

        let tasks = AtomicUsize::new(1);

        thread::scope(|scope| {
            let (queue_tx, queue_rx) = flume::unbounded();
            queue_tx.send(Task::Path(vec![0])).unwrap();

            let mut handles = Vec::with_capacity(search.threads);

            for _ in 0..search.threads {
                let queue_tx = queue_tx.clone();
                let queue_rx = queue_rx.clone();
                let tasks = &tasks;
                let search = &search;

                let future = async move {
                    struct Shutdown(flume::Sender<Task>);
                    impl Drop for Shutdown {
                        fn drop(&mut self) {
                            let _ = self.0.send(Task::Stop);
                        }
                    }
                    let shutdown = Shutdown(queue_tx.clone());

                    let mut matches = Vec::default();

                    let mut cursor = self.cursor().await?;

                    while let Ok(task) = queue_rx.recv() {
                        let Task::Path(path) = task else {
                            break;
                        };

                        assert!(cursor.go_to(&path).await?);

                        if loop {
                            if !search
                                .ignore
                                .iter()
                                .any(|item| item.as_ref() == cursor.path())
                                && (search.pattern)(
                                    &*cursor.value().read().await,
                                )
                            {
                                matches.push(Box::from(cursor.path()));

                                if search.fast_exit {
                                    break true;
                                }
                            }

                            if let Some(total) = cursor.total().await {
                                tasks.fetch_add(total, Ordering::Relaxed);
                                for i in 1..total {
                                    queue_tx
                                        .send(Task::Path(
                                            cursor.path().to_vec().add(i),
                                        ))
                                        .unwrap();
                                }
                            }

                            if tasks.fetch_sub(1, Ordering::Relaxed) == 1 {
                                break true;
                            }

                            if !cursor
                                .walk(Direction::Down(Target::First))
                                .await?
                            {
                                break false;
                            }
                        } {
                            break;
                        }
                    }

                    drop(shutdown);

                    Ok::<_, Error>(matches)
                };

                let handle =
                    scope.spawn(move || futures_lite::future::block_on(future));

                handles.push(handle);
            }

            let mut result = Vec::default();

            for handle in handles {
                let mut matches = handle.join().unwrap()?;
                result.append(&mut matches);
            }

            Ok(result.into_boxed_slice())
        })
    }

    /// # Breadth-first search
    ///
    /// Returns the [`paths`] to all [`nodes`] for which the [`pattern`]
    /// predicate returned `true`.
    ///
    /// Keep in mind that the [`paths`] in the returned array are in random
    /// order.
    ///
    /// ## [`Nodes`] visiting order
    ///
    /// The [`cursor`] sequentially visits all [`nodes`] in the [`tree`] level
    /// by level:
    ///
    /// ```plain
    ///                1
    ///        ┌───────┴───────┐
    ///        2               3
    ///    ┌───┴───┐       ┌───┴───┐
    ///    4       5       6       7
    ///  ┌─┴─┐   ┌─┴─┐   ┌─┴─┐   ┌─┴─┐
    ///  8   9   10  11  12  13  14  15
    /// ```
    ///
    /// ## [`Node`] queue
    ///
    /// It is important to note that `bfs()` and [`dfs()`] functions use an
    /// [unbounded queue] to store [`nodes`] when searching. This difference
    /// affects the execution time, as well as the memory consumption required
    /// to store [`nodes`] in the queue. Read more about this [here].
    ///
    /// ---
    ///
    /// See the [`tree`] documentation for more information.
    ///
    /// [`tree`]: crate::Tree
    /// [`paths`]: crate::Cursor::path()
    /// [`node`]: crate::Node
    /// [`Node`]: crate::Node
    /// [`nodes`]: crate::Node
    /// [`Nodes`]: crate::Node
    /// [`pattern`]: crate::tree::Search::pattern()
    /// [`cursor`]: crate::Cursor
    /// [`dfs()`]: crate::Tree::dfs()
    /// [unbounded queue]: flume::unbounded()
    /// [here]: https://github.com/mnmun/lazy_tree/tree/main/benches/README.md
    pub fn bfs<Query>(
        &self,
        search: Search<Value, Query>,
    ) -> Result<Box<[Box<[usize]>]>, Error>
    where
        Query: Fn(&Value) -> bool + Sync,
        Error: fmt::Debug,
    {
        #[derive(Debug)]
        enum Task {
            Path(Vec<usize>),
            Stop,
        }

        let tasks = AtomicUsize::new(1);

        thread::scope(|scope| {
            let (queue_tx, queue_rx) = flume::unbounded();
            queue_tx.send(Task::Path(vec![0])).unwrap();

            let mut handles = Vec::with_capacity(search.threads);

            for _ in 0..search.threads {
                let queue_tx = queue_tx.clone();
                let queue_rx = queue_rx.clone();
                let tasks = &tasks;
                let search = &search;

                let future = async move {
                    struct Shutdown(flume::Sender<Task>);
                    impl Drop for Shutdown {
                        fn drop(&mut self) {
                            let _ = self.0.send(Task::Stop);
                        }
                    }
                    let shutdown = Shutdown(queue_tx.clone());

                    let mut matches = Vec::default();

                    let mut cursor = self.cursor().await?;

                    while let Ok(task) = queue_rx.recv() {
                        let Task::Path(path) = task else {
                            break;
                        };

                        assert!(cursor.go_to(&path).await?);

                        if !search
                            .ignore
                            .iter()
                            .any(|item| item.as_ref() == cursor.path())
                            && (search.pattern)(&*cursor.value().read().await)
                        {
                            matches.push(Box::from(cursor.path()));

                            if search.fast_exit {
                                break;
                            }
                        }

                        let total = cursor.total().await;

                        if let Some(total) = total {
                            tasks.fetch_add(total, Ordering::Relaxed);
                            for i in 0..total {
                                queue_tx
                                    .send(Task::Path(
                                        cursor.path().to_vec().add(i),
                                    ))
                                    .unwrap();
                            }
                        }

                        if tasks.fetch_sub(1, Ordering::Relaxed) == 1 {
                            break;
                        }
                    }

                    drop(shutdown);

                    Ok::<_, Error>(matches)
                };

                let handle =
                    scope.spawn(move || futures_lite::future::block_on(future));

                handles.push(handle);
            }

            let mut result = Vec::default();

            for handle in handles {
                let mut matches = handle.join().unwrap()?;
                result.append(&mut matches);
            }

            Ok(result.into_boxed_slice())
        })
    }
}

/// # Deallocates the entire [`tree`] of [`nodes`]
///
/// Keep in mind that the removal of [`nodes`] might not be completed
/// immediately.
///
/// ---
///
/// See the [`tree`] documentation for more information.
///
/// [`tree`]: crate::Tree
/// [`nodes`]: crate::Node
impl<Value, Error> Drop for Tree<Value, Error> {
    fn drop(&mut self) {
        let _ = self.cleaning.send(Cleaning::Drop(self.root));
        let _ = self.cleaning.send(Cleaning::Close);
    }
}
