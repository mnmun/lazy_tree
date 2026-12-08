# `search` feature

The `search` feature provides two functions for searching a tree of lazily-created nodes: `bfs()` (breadth-first search) and `dfs()` (depth-first search). These functions use a different order of visiting nodes in the tree, which affects their execution time and the amount of memory required to store nodes in a queue, so when choosing a search function, suited for your specific tree, consider this aspect.

The examples below are based on binary trees similar to those used in the crate's usage example and tests. Please note that results may vary greatly for other tree configurations.

## Execution time

For binary trees, `bfs()` slows down, whereas `dfs()` speeds up, as the number of worker threads increases:

![](https://github.com/mnmun/lazy_tree/blob/main/assets/execution_time.png?raw=true)

## Memory consumption


<img src="https://github.com/mnmun/lazy_tree/blob/main/assets/bfs_visit_order.png?raw=true" align="right" width=300>

<br>
<br>

When using the `bfs()` function, the nodes of a binary tree are visited in the sequential order level by level. As the visit order shows, the number of nodes in the queue doubles with each subsequent level of the binary tree. When the last level is reached, the queue holds `2^depth` nodes (in this example, `depth = 3`).

<br>
<br>

<img src="https://github.com/mnmun/lazy_tree/blob/main/assets/dfs_visit_order.png?raw=true" align="left" width=300>

<br>

The `dfs()` function traverses the tree differently. The cursor descends along the current branch to a leaf node, adding the sibling nodes of each visited node to the queue along the way. When `dfs()` searches a binary tree, the queue never holds all leaf nodes at the same time.

<br>
<br>

The node visit orders described above apply to the single-threaded execution. When multiple threads simultaneously take nodes from the queue and add new ones, the visit order can change significantly, but the underlying principles remain the same.

For a binary tree of depth 10, `bfs()` consumes more memory than `dfs()` because it keeps a larger number of nodes in the queue at once:

![](https://github.com/mnmun/lazy_tree/blob/main/assets/queue_length.png?raw=true)
