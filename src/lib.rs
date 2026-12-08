//! Makes it possible to asynchronously traverse a [`tree`] of lazily-created
//! [`nodes`] using [`cursors`] without having to create the entire [`node`]
//! [`tree`] structure in advance. [`Nodes`] are [created] automatically using
//! [`callbacks`] when the [`cursor`] needs to access them and are deleted when
//! they are no longer used.
//!
//! Used in [`lazy_json`].
//!
//! ## [`Tree`]
//!
//! ![](https://github.com/mnmun/images/blob/main/tree.png?raw=true)
//!
//! [`Tree`] is a wrapper aroung the [`NonNull`] pointer to the `root` [`node`]
//! with the ability to create [`cursors`] for traversing hierarchical structure
//! of lazily-created [`nodes`]. [`Tree`] may have multiple [`cursors`] at the
//! same time, pointing to different [`nodes`] and moving independently of each
//! other.
//!
//! ## [`Cursor`]
//!
//! ![](https://github.com/mnmun/images/blob/main/index_left.png?raw=true)
//!
//! [`Cursor`] is a tool for traversing a [`tree`] of lazily-created [`nodes`].
//! It can move between [`nodes`] within the [`tree`] and provides access to
//! the [`value`] stored in the [`node`] it currently points to. As it moves,
//! the [`cursor`] triggers the [creation] of any [`nodes`] it need to access,
//! as well as the deletion of [`nodes`] that are no longer in use. Each
//! [`cursor`] remains borrowed from its [`tree`] and cannot outlive it.
//!
//! ## [`Callbacks`]
//!
//! ![](https://github.com/mnmun/images/blob/main/telephone.png?raw=true)
//!
//! Each [`node`] in the [`tree`] contains two asynchronous [`callbacks`], which
//! are invoked automatically by the [`cursor`] as it moves through the
//! [`tree`]:
//!
//! - [`total`] - invoked on the [`node`] to which the [`cursor`] has just
//!   moved. It ensures the [`query`] `callback` functions correctly by
//!   calculating the `total` number of child [`nodes`] for a given parent
//!   [`node`]. If this calculation has already been performed for this
//!   [`node`], it is not repeated;
//! - [`query`] - invoked on a parent [`node`] when the [`cursor`] moves to its
//!   child [`node`] that has not yet been created. It handles the creation of
//!   a new child [`node`] only when access to that [`node`] is actually
//!   required.
//!
//! When a [`cursor`] is created, the [`total`] `callback` is called on the
//! `root` [`node`] as if the [`cursor`] had moved to it from its parent
//! [`node`].
//!
//! In this way, a developer can define the logic for constructing a [`tree`] of
//! lazily-created [`nodes`] tailored to their specific use case by implementing
//! these [`callbacks`].
//!
//! ## Safety
//!
//! ![](https://github.com/mnmun/images/blob/main/slippery.png?raw=true)
//!
//! Low-level, pointer-based memory management is verified with [`Miri`], an
//! interpreter that detects undefined behavior at runtime. Testing revealed no
//! undefined behavior.
//!
//! ## Features
//!
//! ![](https://github.com/mnmun/images/blob/main/pot.png?raw=true)
//!
#![doc = document_features::document_features!()]
//!
//! ## Example
//!
//! ![](https://github.com/mnmun/images/blob/main/bulb.png?raw=true)
//!
//! The following example constructs a lazily-created binary [`tree`] from
//! serialized data represented as
//! `[ROOT, LEFT, RIGHT, LEFT-LEFT, LEFT-RIGHT, RIGHT-LEFT, RIGHT-RIGHT, ...]`:
//!
//! ```plain
//!                         ROOT                     
//!              ┌───────────┴───────────┐           
//!             LEFT                   RIGHT         
//!        ┌─────┴─────┐           ┌─────┴─────┐     
//!    LEFT-LEFT   LEFT-RIGHT RIGHT-LEFT  RIGHT-RIGHT
//!       ...         ...         ...         ...
//! ```
//!
//! Let the `source` data be represented by a slice of elements of type
//! `Option<&'static str>`, where missing [`nodes`] are denoted by `None`:
//!
//! ```rust
//! //                                    
//! //                    ROOT            
//! //            ┌────────┴────────┐     
//! //           LEFT             RIGHT   
//! //       ┌────┴────┐            │     
//! //   LEFT-LEFT LEFT-RIGHT  RIGHT-RIGHT
//! //       │                            
//! // LEFT-LEFT-LEFT                     
//! //                                    
//! let source: &'static [Option<&'static str>] = &[
//!     /* [0]          */ Some("ROOT"),
//!     /* [0, 0]       */ Some("LEFT"),
//!     /* [0, 1]       */ Some("RIGHT"),
//!     /* [0, 0, 0]    */ Some("LEFT-LEFT"),
//!     /* [0, 0, 1]    */ Some("LEFT-RIGHT"),
//!     /* [0, 1, 0]    */ None, // RIGHT-LEFT
//!     /* [0, 1, 1]    */ Some("RIGHT-RIGHT"),
//!     /* [0, 0, 0, 0] */ Some("LEFT-LEFT-LEFT"),
//!     /* [0, 0, 0, 1] */ None, // LEFT-LEFT-RIGHT
//! ];
//! ```
//!
//! The `value` stored in each [`node`] consists of the following fields:
//!
//! - `content` - the `&'static str` associated with the [`node`];
//! - `source` - a shared reference to the `source` data;
//! - `left_child_index` - the index of an element in the `source` data that is
//!   associated with the left child [`node`] of this parent [`node`].
//!
//! The `content` field is publicly accessible via a [`cursor`] using the
//! `Deref` trait, while the `source` and `left_child_index` fields are internal
//! states utilized only within the `total` and `query` [`callbacks`]:
//!
//! ```rust
//! # use std::ops::Deref;
//! #
//! // `Value` stored in each node
//! struct Bundle {
//!     // Publicly accessible via the `Deref` trait
//!     content: &'static str,
//!
//!     // Internal state
//!     source: &'static[Option<&'static str>],
//!     left_child_index: usize,
//! }
//!
//! // The `content` field can be accessed via the `value()` method:
//! // `**cursor.value().read().await`
//! impl Deref for Bundle {
//!     type Target = &'static str;
//!
//!     fn deref(&self) -> &Self::Target {
//!         &self.content
//!     }
//! }
//!
//! impl Bundle {
//!     // Method for creating a new bundle
//!     fn new(
//!         content: &'static str,
//!         source: &'static [Option<&'static str>],
//!         left_child_index: usize,
//!     ) -> Self {
//!         Self {
//!             content,
//!             source,
//!             left_child_index,
//!         }
//!     }
//! }
//! ```
//!
//! We need to specify a type to be used for errors returned by the `total` and
//! `query` [`callbacks`]. Since there are no scenarios in this simple example
//! where these [`callbacks`] might fail, this type will not be actually used;
//! it is included here solely for demonstration purposes:
//!
//! ```rust
//! // The errors returned by the callbacks
//! #[derive(Debug)]
//! enum MyError {
//!     TotalError,
//!     QueryError,
//! }
//! ```
//!
//! To define [`callbacks`], we need to implement the [`Callbacks`] trait for a
//! some structure - for example, let's declare a structure called
//! `MyCallbacks`:
//!
//! ```rust
//! struct MyCallbacks;
//! ```
//!
//! Now we can start implementing [`callbacks`] using the [`mod@async_trait`]
//! macro.
//!
//! The [`total`](crate::node::Callbacks::total) determines the `total`
//! number of child [`nodes`] that this parent [`node`] can have and the
//! [`query`](crate::node::Callbacks::query) creates a child [`node`]
//! [`builder`] for the given `index` in the range `0..total`:
//!
//! ```rust
//! # use std::ops::Deref;
//! # use lazy_tree::{node, async_trait};
//! #
//! # // `Value` stored in each node
//! # struct Bundle {
//! #     // Publicly accessible via the `Deref` trait
//! #     content: &'static str,
//! #
//! #     // Internal state
//! #     source: &'static[Option<&'static str>],
//! #     left_child_index: usize,
//! # }
//! #
//! # // The `content` field can be accessed via the `value()` method:
//! # // `**cursor.value().read().await`
//! # impl Deref for Bundle {
//! #     type Target = &'static str;
//! #
//! #     fn deref(&self) -> &Self::Target {
//! #         &self.content
//! #     }
//! # }
//! #
//! # impl Bundle {
//! #     // Method for creating a new bundle
//! #     fn new(
//! #         content: &'static str,
//! #         source: &'static [Option<&'static str>],
//! #         left_child_index: usize,
//! #     ) -> Self {
//! #         Self {
//! #             content,
//! #             source,
//! #             left_child_index,
//! #         }
//! #     }
//! # }
//! #
//! # #[derive(Debug)]
//! # enum MyError {
//! #     TotalError,
//! #     QueryError,
//! # }
//! #
//! # struct MyCallbacks;
//! #
//! #[async_trait]
//! impl node::Callbacks<Bundle, MyError> for MyCallbacks {
//!     async fn total(&self, parent: &mut Bundle) -> Result<usize, MyError> {
//!         // The callback can return an error if necessary:
//!         // if condition {
//!         //     return Err(MyError::TotalError);
//!         // }
//!
//!         let mut total: usize = 0;
//!
//!         if let Some(Some(_)) = parent.source.get(parent.left_child_index) {
//!             total += 1;
//!         }
//!
//!         if let Some(Some(_)) = parent.source.get(parent.left_child_index + 1) {
//!             total += 1;
//!         }
//!
//!         Ok(total)
//!     }
//!
//!     async fn query(
//!         &self,
//!         parent: &mut Bundle,
//!         index: usize,
//!     ) -> Result<node::Builder<Bundle, MyError>, MyError> {
//!         // The callback can return an error if necessary:
//!         // if condition {
//!         //     return Err(MyError::TotalError);
//!         // }
//!
//!         let bundle: Bundle = match (
//!             parent
//!                 .source
//!                 .get(parent.left_child_index)
//!                 .cloned()
//!                 .flatten(),
//!             parent
//!                 .source
//!                 .get(parent.left_child_index + 1)
//!                 .cloned()
//!                 .flatten(),
//!         ) {
//!             (Some(left), _) if index == 0 => Bundle::new(
//!                 left,
//!                 parent.source,
//!                 parent.left_child_index * 2 + 1,
//!             ),
//!             (None, Some(right)) if index == 0 => Bundle::new(
//!                 right,
//!                 parent.source,
//!                 (parent.left_child_index + 1) * 2 + 1,
//!             ),
//!             (Some(_), Some(right)) if index == 1 => Bundle::new(
//!                 right,
//!                 parent.source,
//!                 (parent.left_child_index + 1) * 2 + 1,
//!             ),
//!             _ => unreachable!(),
//!         };
//!
//!         Ok(node::Builder::new(bundle, MyCallbacks))
//!     }
//! }
//! ```
//!
//! Simple function for creating a [`tree`], with validation of the `source`
//! data:
//!
//! ```rust
//! # use std::ops::Deref;
//! #
//! # use lazy_tree::{
//! #     Tree,
//! #     node,
//! #     async_trait,
//! # };
//! #
//! # // `Value` stored in each node
//! # struct Bundle {
//! #     // Publicly accessible via the `Deref` trait
//! #     content: &'static str,
//! #
//! #     // Internal state
//! #     source: &'static[Option<&'static str>],
//! #     left_child_index: usize,
//! # }
//! #
//! # // The `content` field can be accessed via the `value()` method:
//! # // `**cursor.value().read().await`
//! # impl Deref for Bundle {
//! #     type Target = &'static str;
//! #
//! #     fn deref(&self) -> &Self::Target {
//! #         &self.content
//! #     }
//! # }
//! #
//! # impl Bundle {
//! #     // Method for creating a new bundle
//! #     fn new(
//! #         content: &'static str,
//! #         source: &'static [Option<&'static str>],
//! #         left_child_index: usize,
//! #     ) -> Self {
//! #         Self {
//! #             content,
//! #             source,
//! #             left_child_index,
//! #         }
//! #     }
//! # }
//! #
//! # #[derive(Debug)]
//! # enum MyError {
//! #     TotalError,
//! #     QueryError,
//! # }
//! #
//! # struct MyCallbacks;
//! #
//! # #[async_trait]
//! # impl node::Callbacks<Bundle, MyError> for MyCallbacks {
//! #     async fn total(&self, parent: &mut Bundle) -> Result<usize, MyError> {
//! #         // The callback can return an error if necessary:
//! #         // if condition {
//! #         //     return Err(MyError::TotalError);
//! #         // }
//! #
//! #         let mut total: usize = 0;
//! #
//! #         if let Some(Some(_)) = parent.source.get(parent.left_child_index) {
//! #             total += 1;
//! #         }
//! #
//! #         if let Some(Some(_)) = parent.source.get(parent.left_child_index + 1) {
//! #             total += 1;
//! #         }
//! #
//! #         Ok(total)
//! #     }
//! #
//! #     async fn query(
//! #         &self,
//! #         parent: &mut Bundle,
//! #         index: usize,
//! #     ) -> Result<node::Builder<Bundle, MyError>, MyError> {
//! #         // The callback can return an error if necessary:
//! #         // if condition {
//! #         //     return Err(MyError::TotalError);
//! #         // }
//! #
//! #         let bundle: Bundle = match (
//! #             parent
//! #                 .source
//! #                 .get(parent.left_child_index)
//! #                 .cloned()
//! #                 .flatten(),
//! #             parent
//! #                 .source
//! #                 .get(parent.left_child_index + 1)
//! #                 .cloned()
//! #                 .flatten(),
//! #         ) {
//! #             (Some(left), _) if index == 0 => Bundle::new(
//! #                 left,
//! #                 parent.source,
//! #                 parent.left_child_index * 2 + 1,
//! #             ),
//! #             (None, Some(right)) if index == 0 => Bundle::new(
//! #                 right,
//! #                 parent.source,
//! #                 (parent.left_child_index + 1) * 2 + 1,
//! #             ),
//! #             (Some(_), Some(right)) if index == 1 => Bundle::new(
//! #                 right,
//! #                 parent.source,
//! #                 (parent.left_child_index + 1) * 2 + 1,
//! #             ),
//! #             _ => unreachable!(),
//! #         };
//! #
//! #         Ok(node::Builder::new(bundle, MyCallbacks))
//! #     }
//! # }
//! #
//! fn make_tree(
//!     source: &'static [Option<&'static str>]
//! ) -> Tree<Bundle, MyError> {
//!     if source.is_empty() {
//!         panic!("Source is empty");
//!     }
//!
//!     if source[0].is_none() {
//!         panic!("Root is None");
//!     }
//!
//!     Tree::new(node::Builder::new(
//!         Bundle::new(source[0].unwrap(), source, 1),
//!         MyCallbacks,
//!     ))
//! }
//! ```
//!
//! And finally, the binary [`tree`] can be traversed using the [`cursor`]:
//!
//! ```rust
//! # use std::ops::Deref;
//! # use pretty_assertions::assert_eq;
//! #
//! # use lazy_tree::{
//! #     Cursor, Tree,
//! #     cursor::{Direction, Target},
//! #     async_trait,
//! #     node,
//! # };
//! #
//! # // `Value` stored in each node
//! # struct Bundle {
//! #     // Publicly accessible via the `Deref` trait
//! #     content: &'static str,
//! #
//! #     // Internal state
//! #     source: &'static[Option<&'static str>],
//! #     left_child_index: usize,
//! # }
//! #
//! # // The `content` field can be accessed via the `value()` method:
//! # // `**cursor.value().read().await`
//! # impl Deref for Bundle {
//! #     type Target = &'static str;
//! #
//! #     fn deref(&self) -> &Self::Target {
//! #         &self.content
//! #     }
//! # }
//! #
//! # impl Bundle {
//! #     // Method for creating a new bundle
//! #     fn new(
//! #         content: &'static str,
//! #         source: &'static [Option<&'static str>],
//! #         left_child_index: usize,
//! #     ) -> Self {
//! #         Self {
//! #             content,
//! #             source,
//! #             left_child_index,
//! #         }
//! #     }
//! # }
//! #
//! # #[derive(Debug)]
//! # enum MyError {
//! #     TotalError,
//! #     QueryError,
//! # }
//! #
//! # struct MyCallbacks;
//! #
//! # #[async_trait]
//! # impl node::Callbacks<Bundle, MyError> for MyCallbacks {
//! #     async fn total(&self, parent: &mut Bundle) -> Result<usize, MyError> {
//! #         // The callback can return an error if necessary:
//! #         // if condition {
//! #         //     return Err(MyError::TotalError);
//! #         // }
//! #
//! #         let mut total: usize = 0;
//! #
//! #         if let Some(Some(_)) = parent.source.get(parent.left_child_index) {
//! #             total += 1;
//! #         }
//! #
//! #         if let Some(Some(_)) = parent.source.get(parent.left_child_index + 1) {
//! #             total += 1;
//! #         }
//! #
//! #         Ok(total)
//! #     }
//! #
//! #     async fn query(
//! #         &self,
//! #         parent: &mut Bundle,
//! #         index: usize,
//! #     ) -> Result<node::Builder<Bundle, MyError>, MyError> {
//! #         // The callback can return an error if necessary:
//! #         // if condition {
//! #         //     return Err(MyError::TotalError);
//! #         // }
//! #
//! #         let bundle: Bundle = match (
//! #             parent
//! #                 .source
//! #                 .get(parent.left_child_index)
//! #                 .cloned()
//! #                 .flatten(),
//! #             parent
//! #                 .source
//! #                 .get(parent.left_child_index + 1)
//! #                 .cloned()
//! #                 .flatten(),
//! #         ) {
//! #             (Some(left), _) if index == 0 => Bundle::new(
//! #                 left,
//! #                 parent.source,
//! #                 parent.left_child_index * 2 + 1,
//! #             ),
//! #             (None, Some(right)) if index == 0 => Bundle::new(
//! #                 right,
//! #                 parent.source,
//! #                 (parent.left_child_index + 1) * 2 + 1,
//! #             ),
//! #             (Some(_), Some(right)) if index == 1 => Bundle::new(
//! #                 right,
//! #                 parent.source,
//! #                 (parent.left_child_index + 1) * 2 + 1,
//! #             ),
//! #             _ => unreachable!(),
//! #         };
//! #
//! #         Ok(node::Builder::new(bundle, MyCallbacks))
//! #     }
//! # }
//! #
//! # fn make_tree(
//! #     source: &'static [Option<&'static str>]
//! # ) -> Tree<Bundle, MyError> {
//! #     if source.is_empty() {
//! #         panic!("Source is empty");
//! #     }
//! #
//! #     if source[0].is_none() {
//! #         panic!("Root is None");
//! #     }
//! #
//! #     Tree::new(node::Builder::new(
//! #         Bundle::new(source[0].unwrap(), source, 1),
//! #         MyCallbacks,
//! #     ))
//! # }
//! # #[tokio::main]
//! # async fn main() {
//! //                                    
//! //                    ROOT            
//! //            ┌────────┴────────┐     
//! //           LEFT             RIGHT   
//! //       ┌────┴────┐            │     
//! //   LEFT-LEFT LEFT-RIGHT  RIGHT-RIGHT
//! //       │                            
//! // LEFT-LEFT-LEFT                     
//! //                                    
//! let source: &'static [Option<&'static str>] = &[
//!     /* [0]          */ Some("ROOT"),
//!     /* [0, 0]       */ Some("LEFT"),
//!     /* [0, 1]       */ Some("RIGHT"),
//!     /* [0, 0, 0]    */ Some("LEFT-LEFT"),
//!     /* [0, 0, 1]    */ Some("LEFT-RIGHT"),
//!     /* [0, 1, 0]    */ None, // RIGHT-LEFT
//!     /* [0, 1, 1]    */ Some("RIGHT-RIGHT"),
//!     /* [0, 0, 0, 0] */ Some("LEFT-LEFT-LEFT"),
//!     /* [0, 0, 0, 1] */ None, // LEFT-LEFT-RIGHT
//! ];
//!
//! let tree: Tree<Bundle, MyError> = make_tree(source);
//!
//! let mut cursor: Cursor<'_, Bundle, MyError> = tree.cursor().await.unwrap();
//! assert_eq!(cursor.path(), &[0]);
//! assert_eq!(**cursor.value().read().await, "ROOT");
//!
//! cursor.walk(Direction::Down(Target::First)).await.unwrap();
//! assert_eq!(cursor.path(), &[0, 0]);
//! assert_eq!(**cursor.value().read().await, "LEFT");
//!
//! cursor.walk(Direction::Right).await.unwrap();
//! assert_eq!(cursor.path(), &[0, 1]);
//! assert_eq!(**cursor.value().read().await, "RIGHT");
//!
//! cursor.walk(Direction::Down(Target::First)).await.unwrap();
//! assert_eq!(cursor.path(), &[0, 1, 0]);
//! assert_eq!(**cursor.value().read().await, "RIGHT-RIGHT");
//! # }
//! ```
//!
//! The complete example code can be found in the [examples/demo.rs] file and
//! run with the command:
//!
//! ```bash
//! cargo run --example demo
//! ```
//!
//! ## License
//!
//! [MIT](https://github.com/mnmun/lazy_tree/blob/main/LICENSE)
//!
//! [`tree`]: crate::Tree
//! [`tree's`]: crate::Tree
//! [`trees`]: crate::Tree
//! [`node`]: crate::Node
//! [`node's`]: crate::Node
//! [`nodes`]: crate::Node
//! [`builder`]: crate::node::Builder
//! [`NonNull`]: std::ptr::NonNull
//! [`cursor`]: crate::Cursor
//! [`cursors`]: crate::Cursor
//! [`value`]: crate::Node::value()
//! [`callback`]: crate::node::Callbacks
//! [`callbacks`]: crate::node::Callbacks
//! [`Callbacks`]: crate::node::Callbacks
//! [`total`]: crate::node::Callbacks::total
//! [`query`]: crate::node::Callbacks::query
//! [creation]: crate::node::Callbacks::query
//! [created]: crate::node::Callbacks::query
//! [`lazy_json`]: https://github.com/mnmun/lazy_json
//! [`Miri`]: https://github.com/rust-lang/miri
//! [`bfs()`]: crate::Tree::bfs()
//! [`dfs()`]: crate::Tree::dfs()
//! [here]: https://github.com/mnmun/lazy_tree/tree/main/benches/README.md
//! [examples/demo.rs]: https://github.com/mnmun/lazy_tree/blob/main/examples/demo.rs

#![cfg_attr(docsrs, feature(doc_cfg))]
#![allow(dead_code)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]
#![deny(rustdoc::invalid_codeblock_attributes)]
#![deny(rustdoc::invalid_html_tags)]
#![deny(rustdoc::invalid_rust_codeblocks)]
#![deny(rustdoc::unescaped_backticks)]
#![deny(rustdoc::redundant_explicit_links)]

pub mod cursor;
pub mod node;
pub mod tree;

mod utils;

pub use async_trait::async_trait;

pub use cursor::Cursor;
pub use node::Node;
pub use tree::Tree;

#[cfg(test)]
mod tests {

    use std::{ops::Deref, sync::Arc, thread, time::Duration};

    use async_trait::async_trait;
    use pretty_assertions::assert_eq;
    use serial_test::serial;

    macro_rules! runtime_test {
        ($body:ident) => {
            mod $body {
                use super::*;

                #[tokio::test(flavor = "current_thread")]
                #[serial]
                async fn tokio_current() {
                    $body().await
                }

                #[tokio::test(flavor = "multi_thread")]
                #[serial]
                async fn tokio_multi() {
                    $body().await
                }

                #[test]
                #[serial]
                fn futures() {
                    futures::executor::block_on($body())
                }

                #[test]
                #[serial]
                fn futures_lite() {
                    futures_lite::future::block_on($body())
                }

                #[test]
                #[serial]
                fn smol() {
                    smol::block_on($body())
                }
            }
        };
    }

    use crate::{
        Node, Tree,
        cursor::{Direction, Target},
        node,
        tree::Search,
    };

    #[derive(Debug, Clone, PartialEq, Eq)]
    struct Bundle {
        content: &'static str,

        source: &'static [Option<&'static str>],
        left_child_index: usize,
    }

    impl Deref for Bundle {
        type Target = &'static str;

        fn deref(&self) -> &Self::Target {
            &self.content
        }
    }

    impl Bundle {
        fn new(
            content: &'static str,
            source: &'static [Option<&'static str>],
            left_child_index: usize,
        ) -> Self {
            Self {
                content,

                source,
                left_child_index,
            }
        }
    }

    fn binary_tree(
        source: &'static [Option<&'static str>],
    ) -> Tree<Bundle, ()> {
        struct Callbacks;

        #[async_trait]
        impl node::Callbacks<Bundle, ()> for Callbacks {
            async fn total(&self, parent: &mut Bundle) -> Result<usize, ()> {
                let mut total = 0;

                if let Some(Some(_)) =
                    parent.source.get(parent.left_child_index)
                {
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
                        parent.source,
                        parent.left_child_index * 2 + 1,
                    ),
                    (None, Some(right)) if index == 0 => Bundle::new(
                        right,
                        parent.source,
                        (parent.left_child_index + 1) * 2 + 1,
                    ),
                    (Some(_), Some(right)) if index == 1 => Bundle::new(
                        right,
                        parent.source,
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
            Bundle::new(source[0].unwrap(), source, 1),
            Callbacks,
        ))
    }

    /// ```plain
    ///      ROOT
    ///   ┌───┴───┐
    ///   L       R
    /// ┌─┴─┐   ┌─┴─┐
    /// LL  LR  RL  RR
    ///     │   │
    ///    LRL RLL
    /// ```
    const BINARY_0: &[Option<&str>] = &[
        /* [0]          */ Some("ROOT"),
        /* [0, 0]       */ Some("L"),
        /* [0, 1]       */ Some("R"),
        /* [0, 0, 0]    */ Some("LL"),
        /* [0, 0, 1]    */ Some("LR"),
        /* [0, 1, 0]    */ Some("RL"),
        /* [0, 1, 1]    */ Some("RR"),
        /* [0, 0, 0, 0] */ None, // LLL
        /* [0, 0, 0, 1] */ None, // LLR
        /* [0, 0, 1, 0] */ Some("LRL"),
        /* [0, 0, 1, 1] */ None, // LRR
        /* [0, 1, 0, 0] */ Some("RLL"),
        /* [0, 1, 0, 1] */ None, // RLR
        /* [0, 1, 1, 0] */ None, // RRL
        /* [0, 1, 1, 1] */ None, // RRR
    ];

    /// ```plain
    ///  ROOT
    ///   │
    ///   L
    /// ┌─┴─┐
    /// LL  LR
    ///     │
    ///    LRL
    /// ```
    const BINARY_1: &[Option<&str>] = &[
        /* [0]          */ Some("ROOT"),
        /* [0, 0]       */ Some("L"),
        /* [0, 1]       */ None, // R
        /* [0, 0, 0]    */ Some("LL"),
        /* [0, 0, 1]    */ Some("LR"),
        /* [0, 1, 0]    */ None, // RL
        /* [0, 1, 1]    */ None, // RR
        /* [0, 0, 0, 0] */ None, // LLL
        /* [0, 0, 0, 1] */ None, // LLR
        /* [0, 0, 1, 0] */ Some("LRL"),
        /* [0, 0, 1, 1] */ None, // LRR
        /* [0, 1, 0, 0] */ None, // RLL
        /* [0, 1, 0, 1] */ None, // RLR
        /* [0, 1, 1, 0] */ None, // RRL
        /* [0, 1, 1, 1] */ None, // RRR
    ];

    /// ```plain
    ///   ROOT
    ///    │
    ///    L
    ///  ┌─┴─┐
    ///  LL  LR
    ///  │
    /// LLL
    /// ```
    const BINARY_2: &[Option<&str>] = &[
        /* [0]          */ Some("ROOT"),
        /* [0, 0]       */ Some("L"),
        /* [0, 1]       */ None, // R
        /* [0, 0, 0]    */ Some("LL"),
        /* [0, 0, 1]    */ Some("LR"),
        /* [0, 1, 0]    */ None, // RL
        /* [0, 1, 1]    */ None, // RR
        /* [0, 0, 0, 0] */ Some("LLL"),
        /* [0, 0, 0, 1] */ None, // LLR
        /* [0, 0, 1, 0] */ None, // LRL
        /* [0, 0, 1, 1] */ None, // LRR
        /* [0, 1, 0, 0] */ None, // RLL
        /* [0, 1, 0, 1] */ None, // RLR
        /* [0, 1, 1, 0] */ None, // RRL
        /* [0, 1, 1, 1] */ None, // RRR
    ];

    /// ```plain
    ///   ROOT
    ///    │
    ///    L
    ///  ┌─┴─┐
    ///  LL  LR
    ///  │   │
    /// LLL LRL
    ///  │
    /// LLLL
    /// ```
    const BINARY_3: &[Option<&str>] = &[
        /* [0]             */ Some("ROOT"),
        /* [0, 0]          */ Some("L"),
        /* [0, 1]          */ None, // R
        /* [0, 0, 0]       */ Some("LL"),
        /* [0, 0, 1]       */ Some("LR"),
        /* [0, 1, 0]       */ None, // RL
        /* [0, 1, 1]       */ None, // RR
        /* [0, 0, 0, 0]    */ Some("LLL"),
        /* [0, 0, 0, 1]    */ None, // LLR
        /* [0, 0, 1, 0]    */ Some("LRL"),
        /* [0, 0, 1, 1]    */ None, // LRR
        /* [0, 1, 0, 0]    */ None, // RLL
        /* [0, 1, 0, 1]    */ None, // RLR
        /* [0, 1, 1, 0]    */ None, // RRL
        /* [0, 1, 1, 1]    */ None, // RRR
        /* [0, 0, 0, 0, 0] */ Some("LLLL"),
        /* [0, 0, 0, 0, 1] */ None, // LLLR
    ];

    /// ```plain
    ///   ROOT
    ///    │
    ///    L
    ///  ┌─┴─┐
    ///  LL  LR
    ///  │   │
    /// LLL LRL
    ///      │
    ///     LRLL
    /// ```
    const BINARY_4: &[Option<&str>] = &[
        /* [0]             */ Some("ROOT"),
        /* [0, 0]          */ Some("L"),
        /* [0, 1]          */ None, // R
        /* [0, 0, 0]       */ Some("LL"),
        /* [0, 0, 1]       */ Some("LR"),
        /* [0, 1, 0]       */ None, // RL
        /* [0, 1, 1]       */ None, // RR
        /* [0, 0, 0, 0]    */ Some("LLL"),
        /* [0, 0, 0, 1]    */ None, // LLR
        /* [0, 0, 1, 0]    */ Some("LRL"),
        /* [0, 0, 1, 1]    */ None, // LRR
        /* [0, 1, 0, 0]    */ None, // RLL
        /* [0, 1, 0, 1]    */ None, // RLR
        /* [0, 1, 1, 0]    */ None, // RRL
        /* [0, 1, 1, 1]    */ None, // RRR
        /* [0, 0, 0, 0, 0] */ None, // LLLL
        /* [0, 0, 0, 0, 1] */ None, // LLLR
        /* [0, 0, 0, 1, 0] */ None, // LLRL
        /* [0, 0, 0, 1, 1] */ None, // LLRR
        /* [0, 0, 1, 0, 0] */ Some("LRLL"),
        /* [0, 0, 1, 0, 1] */ None, // LRLR
    ];

    /// ```plain
    /// ROOT
    ///  │
    ///  L
    ///  │
    ///  LL
    ///  │
    /// LLL
    ///  │
    /// LLLL
    /// ```
    const LIST: &[Option<&str>] = &[
        /* [0]             */ Some("ROOT"),
        /* [0, 0]          */ Some("L"),
        /* [0, 1]          */ None, // R
        /* [0, 0, 0]       */ Some("LL"),
        /* [0, 0, 1]       */ None, // LR
        /* [0, 1, 0]       */ None, // RL
        /* [0, 1, 1]       */ None, // RR
        /* [0, 0, 0, 0]    */ Some("LLL"),
        /* [0, 0, 0, 1]    */ None, // LLR
        /* [0, 0, 1, 0]    */ None, // LRL
        /* [0, 0, 1, 1]    */ None, // LRR
        /* [0, 1, 0, 0]    */ None, // RLL
        /* [0, 1, 0, 1]    */ None, // RLR
        /* [0, 1, 1, 0]    */ None, // RRL
        /* [0, 1, 1, 1]    */ None, // RRR
        /* [0, 0, 0, 0, 0] */ Some("LLLL"),
        /* [0, 0, 0, 0, 1] */ None, // LLLR
    ];

    /// ```plain
    /// ROOT
    /// ```
    const EMPTY: &[Option<&str>] = &[Some("ROOT"), None, None];

    /// ```plain
    ///               ROOT
    ///        ┌───────┴───────┐
    ///        L               R
    ///    ┌───┴───┐       ┌───┴───┐
    ///    LL      LR      RL      RR
    ///  ┌─┴─┐   ┌─┴─┐   ┌─┴─┐   ┌─┴─┐
    /// LLL LLR LRL LRR RLL RLR RRL RRR
    /// ```
    const BINARY_FULL: &[Option<&str>] = &[
        /* [0]          */ Some("ROOT"),
        /* [0, 0]       */ Some("L"),
        /* [0, 1]       */ Some("R"),
        /* [0, 0, 0]    */ Some("LL"),
        /* [0, 0, 1]    */ Some("LR"),
        /* [0, 1, 0]    */ Some("RL"),
        /* [0, 1, 1]    */ Some("RR"),
        /* [0, 0, 0, 0] */ Some("LLL"),
        /* [0, 0, 0, 1] */ Some("LLR"),
        /* [0, 0, 1, 0] */ Some("LRL"),
        /* [0, 0, 1, 1] */ Some("LRR"),
        /* [0, 1, 0, 0] */ Some("RLL"),
        /* [0, 1, 0, 1] */ Some("RLR"),
        /* [0, 1, 1, 0] */ Some("RRL"),
        /* [0, 1, 1, 1] */ Some("RRR"),
    ];

    runtime_test!(go_to);
    /// Uses [`BINARY_0`]
    async fn go_to() {
        let tree = binary_tree(BINARY_0);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0]);
        assert_eq!(**cursor.value().read().await, "L");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 1]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 1]);
        assert_eq!(**cursor.value().read().await, "R");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LL");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0, 1]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 1]);
        assert_eq!(**cursor.value().read().await, "LR");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 1, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 1, 0]);
        assert_eq!(**cursor.value().read().await, "RL");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 1, 1]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 1, 1]);
        assert_eq!(**cursor.value().read().await, "RR");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0, 1, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 1, 0]);
        assert_eq!(**cursor.value().read().await, "LRL");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 1, 0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 1, 0, 0]);
        assert_eq!(**cursor.value().read().await, "RLL");
        assert!(cursor.node().children().await.is_empty());

        assert!(!cursor.go_to(&[0, 0, 0, 0, 0, 0, 0]).await.unwrap());
    }

    runtime_test!(wrong_go_to);
    /// Uses [`BINARY_0`]
    async fn wrong_go_to() {
        let tree = binary_tree(BINARY_0);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0]);
        assert_eq!(**cursor.value().read().await, "L");
        assert!(cursor.node().children().await.is_empty());

        assert!(!cursor.go_to(&[0, 0, 2]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0]);
        assert_eq!(**cursor.value().read().await, "L");
        assert!(cursor.node().children().await.is_empty());

        assert!(!cursor.go_to(&[0, 1, 2]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 1]);
        assert_eq!(**cursor.value().read().await, "R");
        assert!(cursor.node().children().await.is_empty());

        assert!(!cursor.go_to(&[0, 3, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(!cursor.go_to(&[3, 0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(jump_up_from_root);
    /// Uses [`BINARY_0`]
    ///
    /// Jump from ROOT to LL
    async fn jump_up_from_root() {
        let tree = binary_tree(BINARY_0);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.jump(Direction::Up).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LL");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(jump_up);
    /// Uses [`BINARY_0`]
    ///
    /// Jump from LL to L
    async fn jump_up() {
        let tree = binary_tree(BINARY_0);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LL");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.jump(Direction::Up).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0]);
        assert_eq!(**cursor.value().read().await, "L");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(jump_up_from_root_in_empty_tree);
    /// Uses [`EMPTY`]
    async fn jump_up_from_root_in_empty_tree() {
        let tree = binary_tree(EMPTY);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.jump(Direction::Up).await.unwrap());
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(jump_down_from_leaf);
    /// Uses [`BINARY_0`]
    ///
    /// Jump from RLL to ROOT
    async fn jump_down_from_leaf() {
        let tree = binary_tree(BINARY_0);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 1, 0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 1, 0, 0]);
        assert_eq!(**cursor.value().read().await, "RLL");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.jump(Direction::Down(Target::First)).await.unwrap());
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 1, 0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 1, 0, 0]);
        assert_eq!(**cursor.value().read().await, "RLL");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.jump(Direction::Down(Target::Last)).await.unwrap());
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 1, 0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 1, 0, 0]);
        assert_eq!(**cursor.value().read().await, "RLL");
        assert!(cursor.node().children().await.is_empty());

        assert!(
            cursor
                .jump(Direction::Down(Target::Index(0)))
                .await
                .unwrap()
        );
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 1, 0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 1, 0, 0]);
        assert_eq!(**cursor.value().read().await, "RLL");
        assert!(cursor.node().children().await.is_empty());

        assert!(
            cursor
                .jump(Direction::Down(Target::Index(2)))
                .await
                .unwrap()
        );
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(jump_down);
    /// Uses [`BINARY_0`]
    ///
    /// Jumps from:
    /// - L to LL
    /// - L to LR
    /// - L to ROOT
    async fn jump_down() {
        let tree = binary_tree(BINARY_0);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0]);
        assert_eq!(**cursor.value().read().await, "L");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.jump(Direction::Down(Target::First)).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LL");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0]);
        assert_eq!(**cursor.value().read().await, "L");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.jump(Direction::Down(Target::Last)).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 1]);
        assert_eq!(**cursor.value().read().await, "LR");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0]);
        assert_eq!(**cursor.value().read().await, "L");
        assert!(cursor.node().children().await.is_empty());

        assert!(
            cursor
                .jump(Direction::Down(Target::Index(1)))
                .await
                .unwrap()
        );
        assert_eq!(cursor.path(), &[0, 0, 1]);
        assert_eq!(**cursor.value().read().await, "LR");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0]);
        assert_eq!(**cursor.value().read().await, "L");
        assert!(cursor.node().children().await.is_empty());

        assert!(
            cursor
                .jump(Direction::Down(Target::Index(2)))
                .await
                .unwrap()
        );
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(jump_down_from_root_in_empty_tree);
    /// Uses [`EMPTY`]
    async fn jump_down_from_root_in_empty_tree() {
        let tree = binary_tree(EMPTY);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.jump(Direction::Down(Target::First)).await.unwrap());
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.jump(Direction::Down(Target::Last)).await.unwrap());
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(
            cursor
                .jump(Direction::Down(Target::Index(0)))
                .await
                .unwrap()
        );
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(
            cursor
                .jump(Direction::Down(Target::Index(2)))
                .await
                .unwrap()
        );
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(walk_up_from_root);
    /// Uses [`BINARY_0`]
    ///
    /// Attempt to walk from ROOT to LL
    async fn walk_up_from_root() {
        let tree = binary_tree(BINARY_0);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(!cursor.walk(Direction::Up).await.unwrap());
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(walk_up);
    /// Uses [`BINARY_0`]
    ///
    /// Move from LL to L
    async fn walk_up() {
        let tree = binary_tree(BINARY_0);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LL");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.walk(Direction::Up).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0]);
        assert_eq!(**cursor.value().read().await, "L");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(walk_up_from_root_in_empty_tree);
    /// Uses [`EMPTY`]
    async fn walk_up_from_root_in_empty_tree() {
        let tree = binary_tree(EMPTY);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(!cursor.walk(Direction::Up).await.unwrap());
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(walk_down_from_leaf);
    /// Uses [`BINARY_0`]
    ///
    /// Attempt to walk from RLL to ROOT
    async fn walk_down_from_leaf() {
        let tree = binary_tree(BINARY_0);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 1, 0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 1, 0, 0]);
        assert_eq!(**cursor.value().read().await, "RLL");
        assert!(cursor.node().children().await.is_empty());

        assert!(!cursor.walk(Direction::Down(Target::First)).await.unwrap());
        assert_eq!(cursor.path(), &[0, 1, 0, 0]);
        assert_eq!(**cursor.value().read().await, "RLL");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(walk_down);
    /// Uses [`BINARY_0`]
    ///
    /// Attempts to walk from:
    /// - L to LL
    /// - L to LR
    /// - L to ROOT
    async fn walk_down() {
        let tree = binary_tree(BINARY_0);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0]);
        assert_eq!(**cursor.value().read().await, "L");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.walk(Direction::Down(Target::First)).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LL");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0]);
        assert_eq!(**cursor.value().read().await, "L");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.walk(Direction::Down(Target::Last)).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 1]);
        assert_eq!(**cursor.value().read().await, "LR");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0]);
        assert_eq!(**cursor.value().read().await, "L");
        assert!(cursor.node().children().await.is_empty());

        assert!(
            cursor
                .walk(Direction::Down(Target::Index(1)))
                .await
                .unwrap()
        );
        assert_eq!(cursor.path(), &[0, 0, 1]);
        assert_eq!(**cursor.value().read().await, "LR");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0]);
        assert_eq!(**cursor.value().read().await, "L");
        assert!(cursor.node().children().await.is_empty());

        assert!(
            !cursor
                .walk(Direction::Down(Target::Index(2)))
                .await
                .unwrap()
        );
        assert_eq!(cursor.path(), &[0, 0]);
        assert_eq!(**cursor.value().read().await, "L");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(walk_down_from_root_in_empty_tree);
    /// Uses [`EMPTY`]
    async fn walk_down_from_root_in_empty_tree() {
        let tree = binary_tree(EMPTY);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(!cursor.walk(Direction::Down(Target::First)).await.unwrap());
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(!cursor.walk(Direction::Down(Target::Last)).await.unwrap());
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(
            !cursor
                .walk(Direction::Down(Target::Index(0)))
                .await
                .unwrap()
        );
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(
            !cursor
                .walk(Direction::Down(Target::Index(2)))
                .await
                .unwrap()
        );
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(jump_left_across_tree_different_branch_same_depth);
    /// Uses [`BINARY_0`]
    ///
    /// Jump from LL to RR
    async fn jump_left_across_tree_different_branch_same_depth() {
        let tree = binary_tree(BINARY_0);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LL");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.jump(Direction::Left).await.unwrap());
        assert_eq!(cursor.path(), &[0, 1, 1]);
        assert_eq!(**cursor.value().read().await, "RR");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(jump_left_across_tree_same_branch_same_depth);
    /// Uses [`BINARY_0`]
    ///
    /// Jump from L to R
    async fn jump_left_across_tree_same_branch_same_depth() {
        let tree = binary_tree(BINARY_0);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0]);
        assert_eq!(**cursor.value().read().await, "L");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.jump(Direction::Left).await.unwrap());
        assert_eq!(cursor.path(), &[0, 1]);
        assert_eq!(**cursor.value().read().await, "R");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(jump_left_across_tree_to_shorter_branch);
    /// Uses [`BINARY_2`]
    ///
    /// Jump from LLL to LR
    async fn jump_left_across_tree_to_shorter_branch() {
        let tree = binary_tree(BINARY_2);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0, 0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LLL");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.jump(Direction::Left).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 1]);
        assert_eq!(**cursor.value().read().await, "LR");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(jump_left_across_tree_to_longer_branch);
    /// Uses [`BINARY_1`]
    ///
    /// Jump from LL to LR
    async fn jump_left_across_tree_to_longer_branch() {
        let tree = binary_tree(BINARY_1);
        let mut cursor = tree.cursor().await.unwrap();

        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LL");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.jump(Direction::Left).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 1]);
        assert_eq!(**cursor.value().read().await, "LR");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(jump_left_in_branch_same_depth);
    /// Uses [`BINARY_0`]
    ///
    /// Jump from R to L
    async fn jump_left_in_branch_same_depth() {
        let tree = binary_tree(BINARY_0);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 1]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 1]);
        assert_eq!(**cursor.value().read().await, "R");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.jump(Direction::Left).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0]);
        assert_eq!(**cursor.value().read().await, "L");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(jump_left_between_branches_to_shorter_branch);
    /// Uses [`BINARY_1`]
    ///
    /// Jump from LRL to LL
    async fn jump_left_between_branches_to_shorter_branch() {
        let tree = binary_tree(BINARY_1);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0, 1, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 1, 0]);
        assert_eq!(**cursor.value().read().await, "LRL");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.jump(Direction::Left).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LL");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(jump_left_between_branches_to_longer_branch);
    /// Uses [`BINARY_3`]
    ///
    /// Jump from LRL to LLL
    async fn jump_left_between_branches_to_longer_branch() {
        let tree = binary_tree(BINARY_3);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0, 1, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 1, 0]);
        assert_eq!(**cursor.value().read().await, "LRL");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.jump(Direction::Left).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LLL");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(jump_left_between_branches_same_depth);
    /// Uses [`BINARY_0`]
    ///
    /// Jump from RL to LR
    async fn jump_left_between_branches_same_depth() {
        let tree = binary_tree(BINARY_0);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 1, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 1, 0]);
        assert_eq!(**cursor.value().read().await, "RL");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.jump(Direction::Left).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 1]);
        assert_eq!(**cursor.value().read().await, "LR");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(jump_left_in_list);
    /// Uses [`LIST`]
    async fn jump_left_in_list() {
        let tree = binary_tree(LIST);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LL");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.jump(Direction::Left).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LL");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(jump_left_in_empty_tree);
    /// Uses [`EMPTY`]
    async fn jump_left_in_empty_tree() {
        let tree = binary_tree(EMPTY);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.jump(Direction::Left).await.unwrap());
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(jump_right_across_tree_different_branch_same_depth);
    /// Uses [`BINARY_0`]
    ///
    /// Jump from RR to LL
    async fn jump_right_across_tree_different_branch_same_depth() {
        let tree = binary_tree(BINARY_0);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 1, 1]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 1, 1]);
        assert_eq!(**cursor.value().read().await, "RR");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.jump(Direction::Right).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LL");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(jump_right_across_tree_same_branch_same_depth);
    /// Uses [`BINARY_0`]
    ///
    /// Jump from R to L
    async fn jump_right_across_tree_same_branch_same_depth() {
        let tree = binary_tree(BINARY_0);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 1]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 1]);
        assert_eq!(**cursor.value().read().await, "R");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.jump(Direction::Right).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0]);
        assert_eq!(**cursor.value().read().await, "L");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(jump_right_across_tree_to_shorter_branch);
    /// Uses [`BINARY_1`]
    ///
    /// Jump from LRL to LL
    async fn jump_right_across_tree_to_shorter_branch() {
        let tree = binary_tree(BINARY_1);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0, 1, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 1, 0]);
        assert_eq!(**cursor.value().read().await, "LRL");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.jump(Direction::Right).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LL");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(jump_right_across_tree_to_longer_branch);
    /// Uses [`BINARY_2`]
    ///
    /// Jump from LR to LL
    async fn jump_right_across_tree_to_longer_branch() {
        let tree = binary_tree(BINARY_2);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0, 1]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 1]);
        assert_eq!(**cursor.value().read().await, "LR");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.jump(Direction::Right).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LL");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(jump_right_in_branch_same_depth);
    /// Uses [`BINARY_0`]
    ///
    /// Jump from L to R
    async fn jump_right_in_branch_same_depth() {
        let tree = binary_tree(BINARY_0);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0]);
        assert_eq!(**cursor.value().read().await, "L");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.jump(Direction::Right).await.unwrap());
        assert_eq!(cursor.path(), &[0, 1]);
        assert_eq!(**cursor.value().read().await, "R");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(jump_right_between_branches_to_shorter_branch);
    /// Uses [`BINARY_2`]
    ///
    /// Jump from LLL to LR
    async fn jump_right_between_branches_to_shorter_branch() {
        let tree = binary_tree(BINARY_2);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0, 0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LLL");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.jump(Direction::Right).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 1]);
        assert_eq!(**cursor.value().read().await, "LR");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(jump_right_between_branches_to_longer_branch);
    /// Uses [`BINARY_4`]
    ///
    /// Jump from LLL to LRL
    async fn jump_right_between_branches_to_longer_branch() {
        let tree = binary_tree(BINARY_4);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0, 0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LLL");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.jump(Direction::Right).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 1, 0]);
        assert_eq!(**cursor.value().read().await, "LRL");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(jump_right_between_branches_same_depth);
    /// Uses [`BINARY_0`]
    ///
    /// Jump from LR to RL
    async fn jump_right_between_branches_same_depth() {
        let tree = binary_tree(BINARY_0);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0, 1]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 1]);
        assert_eq!(**cursor.value().read().await, "LR");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.jump(Direction::Right).await.unwrap());
        assert_eq!(cursor.path(), &[0, 1, 0]);
        assert_eq!(**cursor.value().read().await, "RL");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(jump_right_in_list);
    /// Uses [`LIST`]
    async fn jump_right_in_list() {
        let tree = binary_tree(LIST);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LL");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.jump(Direction::Right).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LL");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(jump_right_in_empty_tree);
    /// Uses [`EMPTY`]
    async fn jump_right_in_empty_tree() {
        let tree = binary_tree(EMPTY);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.jump(Direction::Right).await.unwrap());
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(walk_left_across_tree_different_branch_same_depth);
    /// Uses [`BINARY_0`]
    ///
    /// Attempt to walk from LL to RR
    async fn walk_left_across_tree_different_branch_same_depth() {
        let tree = binary_tree(BINARY_0);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LL");
        assert!(cursor.node().children().await.is_empty());

        assert!(!cursor.walk(Direction::Left).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LL");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(walk_left_across_tree_same_branch_same_depth);
    /// Uses [`BINARY_0`]
    ///
    /// Attempt to walk from L to R
    async fn walk_left_across_tree_same_branch_same_depth() {
        let tree = binary_tree(BINARY_0);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0]);
        assert_eq!(**cursor.value().read().await, "L");
        assert!(cursor.node().children().await.is_empty());

        assert!(!cursor.walk(Direction::Left).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0]);
        assert_eq!(**cursor.value().read().await, "L");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(walk_left_across_tree_to_shorter_branch);
    /// Uses [`BINARY_2`]
    ///
    /// Attempt to walk from LLL to LR
    async fn walk_left_across_tree_to_shorter_branch() {
        let tree = binary_tree(BINARY_2);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0, 0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LLL");
        assert!(cursor.node().children().await.is_empty());

        assert!(!cursor.walk(Direction::Left).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LLL");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(walk_left_across_tree_to_longer_branch);
    /// Uses [`BINARY_1`]
    ///
    /// Attempt to walk from LL to LR
    async fn walk_left_across_tree_to_longer_branch() {
        let tree = binary_tree(BINARY_1);
        let mut cursor = tree.cursor().await.unwrap();

        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LL");
        assert!(cursor.node().children().await.is_empty());

        assert!(!cursor.walk(Direction::Left).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LL");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(walk_left_in_branch_same_depth);
    /// Uses [`BINARY_0`]
    ///
    /// Move from R to L
    async fn walk_left_in_branch_same_depth() {
        let tree = binary_tree(BINARY_0);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 1]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 1]);
        assert_eq!(**cursor.value().read().await, "R");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.walk(Direction::Left).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0]);
        assert_eq!(**cursor.value().read().await, "L");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(walk_left_between_branches_to_shorter_branch);
    /// Uses [`BINARY_1`]
    ///
    /// Attempt to walk from LRL to LL
    async fn walk_left_between_branches_to_shorter_branch() {
        let tree = binary_tree(BINARY_1);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0, 1, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 1, 0]);
        assert_eq!(**cursor.value().read().await, "LRL");
        assert!(cursor.node().children().await.is_empty());

        assert!(!cursor.walk(Direction::Left).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 1, 0]);
        assert_eq!(**cursor.value().read().await, "LRL");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(walk_left_between_branches_to_longer_branch);
    /// Uses [`BINARY_3`]
    ///
    /// Attempt to walk from LRL to LLL
    async fn walk_left_between_branches_to_longer_branch() {
        let tree = binary_tree(BINARY_3);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0, 1, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 1, 0]);
        assert_eq!(**cursor.value().read().await, "LRL");
        assert!(cursor.node().children().await.is_empty());

        assert!(!cursor.walk(Direction::Left).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 1, 0]);
        assert_eq!(**cursor.value().read().await, "LRL");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(walk_left_between_branches_same_depth);
    /// Uses [`BINARY_0`]
    ///
    /// Attempt to walk from RL to LR
    async fn walk_left_between_branches_same_depth() {
        let tree = binary_tree(BINARY_0);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 1, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 1, 0]);
        assert_eq!(**cursor.value().read().await, "RL");
        assert!(cursor.node().children().await.is_empty());

        assert!(!cursor.walk(Direction::Left).await.unwrap());
        assert_eq!(cursor.path(), &[0, 1, 0]);
        assert_eq!(**cursor.value().read().await, "RL");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(walk_left_in_list);
    /// Uses [`LIST`]
    async fn walk_left_in_list() {
        let tree = binary_tree(LIST);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LL");
        assert!(cursor.node().children().await.is_empty());

        assert!(!cursor.walk(Direction::Left).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LL");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(walk_left_in_empty_tree);
    /// Uses [`EMPTY`]
    async fn walk_left_in_empty_tree() {
        let tree = binary_tree(EMPTY);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(!cursor.walk(Direction::Left).await.unwrap());
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(walk_right_across_tree_different_branch_same_depth);
    /// Uses [`BINARY_0`]
    ///
    /// Attempt to walk from RR to LL
    async fn walk_right_across_tree_different_branch_same_depth() {
        let tree = binary_tree(BINARY_0);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 1, 1]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 1, 1]);
        assert_eq!(**cursor.value().read().await, "RR");
        assert!(cursor.node().children().await.is_empty());

        assert!(!cursor.walk(Direction::Right).await.unwrap());
        assert_eq!(cursor.path(), &[0, 1, 1]);
        assert_eq!(**cursor.value().read().await, "RR");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(walk_right_across_tree_same_branch_same_depth);
    /// Uses [`BINARY_0`]
    ///
    /// Attempt to walk from R to L
    async fn walk_right_across_tree_same_branch_same_depth() {
        let tree = binary_tree(BINARY_0);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 1]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 1]);
        assert_eq!(**cursor.value().read().await, "R");
        assert!(cursor.node().children().await.is_empty());

        assert!(!cursor.walk(Direction::Right).await.unwrap());
        assert_eq!(cursor.path(), &[0, 1]);
        assert_eq!(**cursor.value().read().await, "R");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(walk_right_across_tree_to_shorter_branch);
    /// Uses [`BINARY_1`]
    ///
    /// Attempt to walk from LRL to LL
    async fn walk_right_across_tree_to_shorter_branch() {
        let tree = binary_tree(BINARY_1);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0, 1, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 1, 0]);
        assert_eq!(**cursor.value().read().await, "LRL");
        assert!(cursor.node().children().await.is_empty());

        assert!(!cursor.walk(Direction::Right).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 1, 0]);
        assert_eq!(**cursor.value().read().await, "LRL");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(walk_right_across_tree_to_longer_branch);
    /// Uses [`BINARY_2`]
    ///
    /// Attempt to walk from LR to LL
    async fn walk_right_across_tree_to_longer_branch() {
        let tree = binary_tree(BINARY_2);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0, 1]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 1]);
        assert_eq!(**cursor.value().read().await, "LR");
        assert!(cursor.node().children().await.is_empty());

        assert!(!cursor.walk(Direction::Right).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 1]);
        assert_eq!(**cursor.value().read().await, "LR");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(walk_right_in_branch_same_depth);
    /// Uses [`BINARY_0`]
    ///
    /// Move from L to R
    async fn walk_right_in_branch_same_depth() {
        let tree = binary_tree(BINARY_0);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0]);
        assert_eq!(**cursor.value().read().await, "L");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.walk(Direction::Right).await.unwrap());
        assert_eq!(cursor.path(), &[0, 1]);
        assert_eq!(**cursor.value().read().await, "R");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(walk_right_between_branches_to_shorter_branch);
    /// Uses [`BINARY_2`]
    ///
    /// Attempt to walk from LLL to LR
    async fn walk_right_between_branches_to_shorter_branch() {
        let tree = binary_tree(BINARY_2);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0, 0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LLL");
        assert!(cursor.node().children().await.is_empty());

        assert!(!cursor.walk(Direction::Right).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LLL");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(walk_right_between_branches_to_longer_branch);
    /// Uses [`BINARY_4`]
    ///
    /// Attempt to walk from LLL to LRL
    async fn walk_right_between_branches_to_longer_branch() {
        let tree = binary_tree(BINARY_4);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0, 0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LLL");
        assert!(cursor.node().children().await.is_empty());

        assert!(!cursor.walk(Direction::Right).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LLL");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(walk_right_between_branches_same_depth);
    /// Uses [`BINARY_0`]
    ///
    /// Attempt to walk from LR to RL
    async fn walk_right_between_branches_same_depth() {
        let tree = binary_tree(BINARY_0);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0, 1]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 1]);
        assert_eq!(**cursor.value().read().await, "LR");
        assert!(cursor.node().children().await.is_empty());

        assert!(!cursor.walk(Direction::Right).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 1]);
        assert_eq!(**cursor.value().read().await, "LR");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(walk_right_in_list);
    /// Uses [`LIST`]
    async fn walk_right_in_list() {
        let tree = binary_tree(LIST);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(cursor.go_to(&[0, 0, 0]).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LL");
        assert!(cursor.node().children().await.is_empty());

        assert!(!cursor.walk(Direction::Right).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0, 0]);
        assert_eq!(**cursor.value().read().await, "LL");
        assert!(cursor.node().children().await.is_empty());
    }

    runtime_test!(walk_right_in_empty_tree);
    /// Uses [`EMPTY`]
    async fn walk_right_in_empty_tree() {
        let tree = binary_tree(EMPTY);
        let mut cursor = tree.cursor().await.unwrap();
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());

        assert!(!cursor.walk(Direction::Right).await.unwrap());
        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());
    }

    #[tokio::test]
    #[serial]
    /// Uses [`BINARY_FULL`]
    async fn cursor_drop() {
        let tree = binary_tree(BINARY_FULL);
        let mut cursor = tree.cursor().await.unwrap();

        assert_eq!(cursor.path(), &[0]);
        assert_eq!(**cursor.value().read().await, "ROOT");
        assert!(cursor.node().children().await.is_empty());
        assert_eq!(*Node::from_link(cursor.link).in_use().await, 1);
        assert!(Node::from_link(cursor.link).children().await.is_empty());
        let root = Node::from_link(tree.root);
        assert_eq!(*root.in_use().await, 1);
        assert!(root.children().await.is_empty());

        assert!(cursor.walk(Direction::Down(Target::First)).await.unwrap());
        assert_eq!(cursor.path(), &[0, 0]);
        assert_eq!(**cursor.value().read().await, "L");
        assert!(cursor.node().children().await.is_empty());
        assert_eq!(*Node::from_link(cursor.link).in_use().await, 1);
        assert!(Node::from_link(cursor.link).children().await.is_empty());
        let root = Node::from_link(tree.root);
        assert_eq!(*root.in_use().await, 1);
        assert!(!root.children().await.is_empty());

        drop(cursor);

        tokio::time::sleep(Duration::from_secs(1)).await;

        let root = Node::from_link(tree.root);
        assert_eq!(*root.in_use().await, 0);
        assert!(root.children().await.is_empty());
    }

    #[test]
    #[serial]
    fn dfs() {
        let tree = binary_tree(BINARY_FULL);

        assert!(
            tree.dfs(
                Search::new(1, |bundle: &Bundle| bundle.content == "ROOT")
                    .with_ignore([[0]])
            )
            .unwrap()
            .is_empty()
        );

        assert!(tree.dfs(Search::new(1, |bundle: &Bundle| bundle.content == "ROOT"))
            .unwrap()
            .iter()
            .map(|boxed| boxed.as_ref())
            .eq([&[0]]));

        assert!(
            tree.dfs(Search::new(2, |bundle: &Bundle| bundle.content == "L"))
                .unwrap()
                .iter()
                .map(|boxed| boxed.as_ref())
                .eq([&[0, 0]])
        );

        assert!(
            tree.dfs(Search::new(3, |bundle: &Bundle| bundle.content == "R"))
                .unwrap()
                .iter()
                .map(|boxed| boxed.as_ref())
                .eq([&[0, 1]])
        );

        assert!(
            tree.dfs(Search::new(4, |bundle: &Bundle| bundle.content == "LL"))
                .unwrap()
                .iter()
                .map(|boxed| boxed.as_ref())
                .eq([&[0, 0, 0]])
        );

        assert!(
            tree.dfs(Search::new(1, |bundle: &Bundle| bundle.content == "LR"))
                .unwrap()
                .iter()
                .map(|boxed| boxed.as_ref())
                .eq([&[0, 0, 1]])
        );

        assert!(
            tree.dfs(Search::new(2, |bundle: &Bundle| bundle.content == "RL"))
                .unwrap()
                .iter()
                .map(|boxed| boxed.as_ref())
                .eq([&[0, 1, 0]])
        );

        assert!(
            tree.dfs(Search::new(3, |bundle: &Bundle| bundle.content == "RR"))
                .unwrap()
                .iter()
                .map(|boxed| boxed.as_ref())
                .eq([&[0, 1, 1]])
        );

        assert!(
            tree.dfs(Search::new(4, |bundle: &Bundle| bundle.content == "LLL"))
                .unwrap()
                .iter()
                .map(|boxed| boxed.as_ref())
                .eq([&[0, 0, 0, 0]])
        );

        assert!(
            tree.dfs(Search::new(1, |bundle: &Bundle| bundle.content == "LLR"))
                .unwrap()
                .iter()
                .map(|boxed| boxed.as_ref())
                .eq([&[0, 0, 0, 1]])
        );

        assert!(
            tree.dfs(Search::new(2, |bundle: &Bundle| bundle.content == "LRL"))
                .unwrap()
                .iter()
                .map(|boxed| boxed.as_ref())
                .eq([&[0, 0, 1, 0]])
        );

        assert!(
            tree.dfs(Search::new(3, |bundle: &Bundle| bundle.content == "LRR"))
                .unwrap()
                .iter()
                .map(|boxed| boxed.as_ref())
                .eq([&[0, 0, 1, 1]])
        );

        assert!(
            tree.dfs(Search::new(4, |bundle: &Bundle| bundle.content == "RLL"))
                .unwrap()
                .iter()
                .map(|boxed| boxed.as_ref())
                .eq([&[0, 1, 0, 0]])
        );

        assert!(
            tree.dfs(Search::new(1, |bundle: &Bundle| bundle.content == "RLR"))
                .unwrap()
                .iter()
                .map(|boxed| boxed.as_ref())
                .eq([&[0, 1, 0, 1]])
        );

        assert!(
            tree.dfs(Search::new(2, |bundle: &Bundle| bundle.content == "RRL"))
                .unwrap()
                .iter()
                .map(|boxed| boxed.as_ref())
                .eq([&[0, 1, 1, 0]])
        );

        assert!(
            tree.dfs(Search::new(3, |bundle: &Bundle| bundle.content == "RRR"))
                .unwrap()
                .iter()
                .map(|boxed| boxed.as_ref())
                .eq([&[0, 1, 1, 1]])
        );
    }

    #[test]
    #[serial]
    fn bfs() {
        let tree = binary_tree(BINARY_FULL);

        assert!(
            tree.bfs(
                Search::new(1, |bundle: &Bundle| bundle.content == "ROOT")
                    .with_ignore([[0]])
            )
            .unwrap()
            .is_empty()
        );

        assert!(
            tree.bfs(Search::new(1, |bundle: &Bundle| bundle.content == "ROOT"))
                .unwrap()
                .iter()
                .map(|boxed| boxed.as_ref())
                .eq([&[0]])
        );

        assert!(
            tree.bfs(Search::new(2, |bundle: &Bundle| bundle.content == "L"))
                .unwrap()
                .iter()
                .map(|boxed| boxed.as_ref())
                .eq([&[0, 0]])
        );

        assert!(
            tree.bfs(Search::new(3, |bundle: &Bundle| bundle.content == "R"))
                .unwrap()
                .iter()
                .map(|boxed| boxed.as_ref())
                .eq([&[0, 1]])
        );

        assert!(
            tree.bfs(Search::new(4, |bundle: &Bundle| bundle.content == "LL"))
                .unwrap()
                .iter()
                .map(|boxed| boxed.as_ref())
                .eq([&[0, 0, 0]])
        );

        assert!(
            tree.bfs(Search::new(1, |bundle: &Bundle| bundle.content == "LR"))
                .unwrap()
                .iter()
                .map(|boxed| boxed.as_ref())
                .eq([&[0, 0, 1]])
        );

        assert!(
            tree.bfs(Search::new(2, |bundle: &Bundle| bundle.content == "RL"))
                .unwrap()
                .iter()
                .map(|boxed| boxed.as_ref())
                .eq([&[0, 1, 0]])
        );

        assert!(
            tree.bfs(Search::new(3, |bundle: &Bundle| bundle.content == "RR"))
                .unwrap()
                .iter()
                .map(|boxed| boxed.as_ref())
                .eq([&[0, 1, 1]])
        );

        assert!(
            tree.bfs(Search::new(4, |bundle: &Bundle| bundle.content == "LLL"))
                .unwrap()
                .iter()
                .map(|boxed| boxed.as_ref())
                .eq([&[0, 0, 0, 0]])
        );

        assert!(
            tree.bfs(Search::new(1, |bundle: &Bundle| bundle.content == "LLR"))
                .unwrap()
                .iter()
                .map(|boxed| boxed.as_ref())
                .eq([&[0, 0, 0, 1]])
        );

        assert!(
            tree.bfs(Search::new(2, |bundle: &Bundle| bundle.content == "LRL"))
                .unwrap()
                .iter()
                .map(|boxed| boxed.as_ref())
                .eq([&[0, 0, 1, 0]])
        );

        assert!(
            tree.bfs(Search::new(3, |bundle: &Bundle| bundle.content == "LRR"))
                .unwrap()
                .iter()
                .map(|boxed| boxed.as_ref())
                .eq([&[0, 0, 1, 1]])
        );

        assert!(
            tree.bfs(Search::new(4, |bundle: &Bundle| bundle.content == "RLL"))
                .unwrap()
                .iter()
                .map(|boxed| boxed.as_ref())
                .eq([&[0, 1, 0, 0]])
        );

        assert!(
            tree.bfs(Search::new(1, |bundle: &Bundle| bundle.content == "RLR"))
                .unwrap()
                .iter()
                .map(|boxed| boxed.as_ref())
                .eq([&[0, 1, 0, 1]])
        );

        assert!(
            tree.bfs(Search::new(2, |bundle: &Bundle| bundle.content == "RRL"))
                .unwrap()
                .iter()
                .map(|boxed| boxed.as_ref())
                .eq([&[0, 1, 1, 0]])
        );

        assert!(
            tree.bfs(Search::new(3, |bundle: &Bundle| bundle.content == "RRR"))
                .unwrap()
                .iter()
                .map(|boxed| boxed.as_ref())
                .eq([&[0, 1, 1, 1]])
        );
    }

    runtime_test!(multiple_cursors_sequentially);
    /// Uses [`BINARY_FULL`]
    async fn multiple_cursors_sequentially() {
        let amount = 10000;
        let tree = binary_tree(BINARY_FULL);

        let mut cursor_0 = tree.cursor().await.unwrap();
        assert_eq!(cursor_0.path(), &[0]);
        assert_eq!(**cursor_0.value().read().await, "ROOT");
        assert!(cursor_0.node().children().await.is_empty());
        let mut cursor_1 = tree.cursor().await.unwrap();
        assert_eq!(cursor_1.path(), &[0]);
        assert_eq!(**cursor_1.value().read().await, "ROOT");
        assert!(cursor_1.node().children().await.is_empty());

        let mut cursor_2 = tree.cursor().await.unwrap();
        assert_eq!(cursor_2.path(), &[0]);
        assert_eq!(**cursor_2.value().read().await, "ROOT");
        assert!(cursor_2.node().children().await.is_empty());
        let mut cursor_3 = tree.cursor().await.unwrap();
        assert_eq!(cursor_3.path(), &[0]);
        assert_eq!(**cursor_3.value().read().await, "ROOT");
        assert!(cursor_3.node().children().await.is_empty());

        let mut cursor_4 = tree.cursor().await.unwrap();
        assert_eq!(cursor_4.path(), &[0]);
        assert_eq!(**cursor_4.value().read().await, "ROOT");
        assert!(cursor_4.node().children().await.is_empty());
        let mut cursor_5 = tree.cursor().await.unwrap();
        assert_eq!(cursor_5.path(), &[0]);
        assert_eq!(**cursor_5.value().read().await, "ROOT");
        assert!(cursor_5.node().children().await.is_empty());

        assert!(cursor_0.go_to(&[0, 0]).await.unwrap()); // ->
        assert_eq!(cursor_0.path(), &[0, 0]);
        assert_eq!(**cursor_0.value().read().await, "L");
        assert!(cursor_0.node().children().await.is_empty());
        assert!(cursor_1.go_to(&[0, 1]).await.unwrap()); // <-
        assert_eq!(cursor_1.path(), &[0, 1]);
        assert_eq!(**cursor_1.value().read().await, "R");
        assert!(cursor_1.node().children().await.is_empty());

        assert!(cursor_2.go_to(&[0, 0, 0]).await.unwrap()); // ->
        assert_eq!(cursor_2.path(), &[0, 0, 0]);
        assert_eq!(**cursor_2.value().read().await, "LL");
        assert!(cursor_2.node().children().await.is_empty());
        assert!(cursor_3.go_to(&[0, 1, 1]).await.unwrap()); // <-
        assert_eq!(cursor_3.path(), &[0, 1, 1]);
        assert_eq!(**cursor_3.value().read().await, "RR");
        assert!(cursor_3.node().children().await.is_empty());

        assert!(cursor_4.go_to(&[0, 0, 0, 0]).await.unwrap()); // ->
        assert_eq!(cursor_4.path(), &[0, 0, 0, 0]);
        assert_eq!(**cursor_4.value().read().await, "LLL");
        assert!(cursor_4.node().children().await.is_empty());
        assert!(cursor_5.go_to(&[0, 1, 1, 1]).await.unwrap()); // <-
        assert_eq!(cursor_5.path(), &[0, 1, 1, 1]);
        assert_eq!(**cursor_5.value().read().await, "RRR");
        assert!(cursor_5.node().children().await.is_empty());

        for _ in 0..amount {
            assert!(cursor_0.jump(Direction::Right).await.unwrap());
            assert!(cursor_0.jump(Direction::Right).await.unwrap());
            assert!(cursor_1.jump(Direction::Left).await.unwrap());
            assert!(cursor_1.jump(Direction::Left).await.unwrap());

            assert!(cursor_2.jump(Direction::Right).await.unwrap());
            assert!(cursor_2.jump(Direction::Right).await.unwrap());
            assert!(cursor_2.jump(Direction::Right).await.unwrap());
            assert!(cursor_2.jump(Direction::Right).await.unwrap());
            assert!(cursor_3.jump(Direction::Left).await.unwrap());
            assert!(cursor_3.jump(Direction::Left).await.unwrap());
            assert!(cursor_3.jump(Direction::Left).await.unwrap());
            assert!(cursor_3.jump(Direction::Left).await.unwrap());

            assert!(cursor_4.jump(Direction::Right).await.unwrap());
            assert!(cursor_4.jump(Direction::Right).await.unwrap());
            assert!(cursor_4.jump(Direction::Right).await.unwrap());
            assert!(cursor_4.jump(Direction::Right).await.unwrap());
            assert!(cursor_4.jump(Direction::Right).await.unwrap());
            assert!(cursor_4.jump(Direction::Right).await.unwrap());
            assert!(cursor_4.jump(Direction::Right).await.unwrap());
            assert!(cursor_4.jump(Direction::Right).await.unwrap());
            assert!(cursor_5.jump(Direction::Left).await.unwrap());
            assert!(cursor_5.jump(Direction::Left).await.unwrap());
            assert!(cursor_5.jump(Direction::Left).await.unwrap());
            assert!(cursor_5.jump(Direction::Left).await.unwrap());
            assert!(cursor_5.jump(Direction::Left).await.unwrap());
            assert!(cursor_5.jump(Direction::Left).await.unwrap());
            assert!(cursor_5.jump(Direction::Left).await.unwrap());
            assert!(cursor_5.jump(Direction::Left).await.unwrap());
        }
    }

    #[tokio::test]
    #[serial]
    async fn multiple_cursors_concurrently() {
        let amount = 10000;
        let tree = Arc::new(binary_tree(BINARY_FULL));

        let task_0 = tokio::spawn({
            let tree = tree.clone();

            async move {
                let mut cursor_0 = tree.cursor().await.unwrap();
                let mut cursor_1 = tree.cursor().await.unwrap();

                assert!(cursor_0.go_to(&[0, 0]).await.unwrap()); // ->
                assert!(cursor_1.go_to(&[0, 1]).await.unwrap()); // <-

                for _ in 0..amount {
                    assert!(cursor_0.jump(Direction::Right).await.unwrap());
                    assert!(cursor_0.jump(Direction::Right).await.unwrap());
                    assert!(cursor_1.jump(Direction::Left).await.unwrap());
                    assert!(cursor_1.jump(Direction::Left).await.unwrap());
                }
            }
        });

        let task_1 = tokio::spawn({
            let tree = tree.clone();

            async move {
                let mut cursor_2 = tree.cursor().await.unwrap();
                let mut cursor_3 = tree.cursor().await.unwrap();

                assert!(cursor_2.go_to(&[0, 0, 0]).await.unwrap()); // ->
                assert!(cursor_3.go_to(&[0, 1, 1]).await.unwrap()); // <-

                for _ in 0..amount {
                    assert!(cursor_2.jump(Direction::Right).await.unwrap());
                    assert!(cursor_2.jump(Direction::Right).await.unwrap());
                    assert!(cursor_2.jump(Direction::Right).await.unwrap());
                    assert!(cursor_2.jump(Direction::Right).await.unwrap());
                    assert!(cursor_3.jump(Direction::Left).await.unwrap());
                    assert!(cursor_3.jump(Direction::Left).await.unwrap());
                    assert!(cursor_3.jump(Direction::Left).await.unwrap());
                    assert!(cursor_3.jump(Direction::Left).await.unwrap());
                }
            }
        });

        let task_2 = tokio::spawn({
            let tree = tree.clone();

            async move {
                let mut cursor_4 = tree.cursor().await.unwrap();
                let mut cursor_5 = tree.cursor().await.unwrap();

                assert!(cursor_4.go_to(&[0, 0, 0, 0]).await.unwrap()); // ->
                assert!(cursor_5.go_to(&[0, 1, 1, 1]).await.unwrap()); // <-

                for _ in 0..amount {
                    assert!(cursor_4.jump(Direction::Right).await.unwrap());
                    assert!(cursor_4.jump(Direction::Right).await.unwrap());
                    assert!(cursor_4.jump(Direction::Right).await.unwrap());
                    assert!(cursor_4.jump(Direction::Right).await.unwrap());
                    assert!(cursor_4.jump(Direction::Right).await.unwrap());
                    assert!(cursor_4.jump(Direction::Right).await.unwrap());
                    assert!(cursor_4.jump(Direction::Right).await.unwrap());
                    assert!(cursor_4.jump(Direction::Right).await.unwrap());
                    assert!(cursor_5.jump(Direction::Left).await.unwrap());
                    assert!(cursor_5.jump(Direction::Left).await.unwrap());
                    assert!(cursor_5.jump(Direction::Left).await.unwrap());
                    assert!(cursor_5.jump(Direction::Left).await.unwrap());
                    assert!(cursor_5.jump(Direction::Left).await.unwrap());
                    assert!(cursor_5.jump(Direction::Left).await.unwrap());
                    assert!(cursor_5.jump(Direction::Left).await.unwrap());
                    assert!(cursor_5.jump(Direction::Left).await.unwrap());
                }
            }
        });

        let (result_0, result_1, result_2) =
            tokio::join!(task_0, task_1, task_2);

        result_0.unwrap();
        result_1.unwrap();
        result_2.unwrap();
    }

    #[test]
    #[serial]
    fn multiple_cursors_parallel() {
        let amount = 10000;
        let tree = Arc::new(binary_tree(BINARY_FULL));

        thread::scope(|scope| {
            scope.spawn({
                let tree = tree.clone();

                move || {
                    let rt = tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build()
                        .unwrap();

                    rt.block_on(async move {
                        let mut cursor_0 = tree.cursor().await.unwrap();
                        let mut cursor_1 = tree.cursor().await.unwrap();

                        assert!(cursor_0.go_to(&[0, 0]).await.unwrap()); // ->
                        assert!(cursor_1.go_to(&[0, 1]).await.unwrap()); // <-

                        for _ in 0..amount {
                            assert!(
                                cursor_0.jump(Direction::Right).await.unwrap()
                            );
                            assert!(
                                cursor_0.jump(Direction::Right).await.unwrap()
                            );
                            assert!(
                                cursor_1.jump(Direction::Left).await.unwrap()
                            );
                            assert!(
                                cursor_1.jump(Direction::Left).await.unwrap()
                            );
                        }
                    });
                }
            });

            scope.spawn({
                let tree = tree.clone();

                move || {
                    futures_lite::future::block_on(async move {
                        let mut cursor_2 = tree.cursor().await.unwrap();
                        let mut cursor_3 = tree.cursor().await.unwrap();

                        assert!(cursor_2.go_to(&[0, 0, 0]).await.unwrap()); // ->
                        assert!(cursor_3.go_to(&[0, 1, 1]).await.unwrap()); // <-

                        for _ in 0..amount {
                            assert!(
                                cursor_2.jump(Direction::Right).await.unwrap()
                            );
                            assert!(
                                cursor_2.jump(Direction::Right).await.unwrap()
                            );
                            assert!(
                                cursor_2.jump(Direction::Right).await.unwrap()
                            );
                            assert!(
                                cursor_2.jump(Direction::Right).await.unwrap()
                            );
                            assert!(
                                cursor_3.jump(Direction::Left).await.unwrap()
                            );
                            assert!(
                                cursor_3.jump(Direction::Left).await.unwrap()
                            );
                            assert!(
                                cursor_3.jump(Direction::Left).await.unwrap()
                            );
                            assert!(
                                cursor_3.jump(Direction::Left).await.unwrap()
                            );
                        }
                    });
                }
            });

            scope.spawn({
                let tree = tree.clone();

                move || {
                    futures::executor::block_on(async move {
                        let mut cursor_4 = tree.cursor().await.unwrap();
                        let mut cursor_5 = tree.cursor().await.unwrap();

                        assert!(cursor_4.go_to(&[0, 0, 0, 0]).await.unwrap()); // ->
                        assert!(cursor_5.go_to(&[0, 1, 1, 1]).await.unwrap()); // <-

                        for _ in 0..amount {
                            assert!(
                                cursor_4.jump(Direction::Right).await.unwrap()
                            );
                            assert!(
                                cursor_4.jump(Direction::Right).await.unwrap()
                            );
                            assert!(
                                cursor_4.jump(Direction::Right).await.unwrap()
                            );
                            assert!(
                                cursor_4.jump(Direction::Right).await.unwrap()
                            );
                            assert!(
                                cursor_4.jump(Direction::Right).await.unwrap()
                            );
                            assert!(
                                cursor_4.jump(Direction::Right).await.unwrap()
                            );
                            assert!(
                                cursor_4.jump(Direction::Right).await.unwrap()
                            );
                            assert!(
                                cursor_4.jump(Direction::Right).await.unwrap()
                            );
                            assert!(
                                cursor_5.jump(Direction::Left).await.unwrap()
                            );
                            assert!(
                                cursor_5.jump(Direction::Left).await.unwrap()
                            );
                            assert!(
                                cursor_5.jump(Direction::Left).await.unwrap()
                            );
                            assert!(
                                cursor_5.jump(Direction::Left).await.unwrap()
                            );
                            assert!(
                                cursor_5.jump(Direction::Left).await.unwrap()
                            );
                            assert!(
                                cursor_5.jump(Direction::Left).await.unwrap()
                            );
                            assert!(
                                cursor_5.jump(Direction::Left).await.unwrap()
                            );
                            assert!(
                                cursor_5.jump(Direction::Left).await.unwrap()
                            );
                        }
                    });
                }
            });
        });
    }
}
