pub mod bst;
pub mod node;

use bst::bst::Tree;

fn main() {
    let mut tree: Tree<i32> = Tree::new();

    //Root
    tree.insert(100);

    //Left
    tree.insert(50);
    tree.insert(45);
    tree.insert(60);

    //Right
    tree.insert(200);
    tree.insert(150);
    tree.insert(250);

    tree.remove(60);
    tree.remove(200);

    tree.in_order_traversal();
}
