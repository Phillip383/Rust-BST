pub mod bst {
    use crate::node::node::Node;

    pub struct Tree<T: PartialOrd + std::fmt::Debug> {
        root: Option<Box<Node<T>>>,
    }

    impl<T: PartialOrd + std::fmt::Debug> Tree<T> {
        pub fn new() -> Tree<T> {
            Tree { root: None }
        }

        pub fn insert(&mut self, data: T) {
            if self.root.is_none() {
                self.root = Some(Box::new(Node::new(data)));
            } else {
                if let Some(root) = self.root.as_mut() {
                    if data < root.data {
                        Self::insert_recurse(&mut root.left, data); //Recurse Left
                    } else if data > root.data {
                        Self::insert_recurse(&mut root.right, data); //Recurse Right
                    }
                }
            }
        }

        pub fn remove(&mut self, data: T) {
            self.root = Self::remove_recurse(&mut self.root, data);
        }

        pub fn search(&self, data: T) -> Option<&T> {
            if let Some(node) = &self.root {
                if node.data == data {
                    return Some(&node.data); // Return root
                } else if node.data < data {
                    return Self::search_recurse(&node.left, data);
                } else {
                    return Self::search_recurse(&node.right, data); //Search right
                }
            } else {
                return None; // Tree is empty
            }
        }

        pub fn in_order_traversal(&self) {
            Self::in_order_traversal_recurse(&self.root);
        }

        //Internal

        fn insert_recurse(node: &mut Option<Box<Node<T>>>, data: T) {
            if node.is_none() {
                //Empty position found, add the node.
                *node = Option::Some(Box::new(Node::new(data)));
            } else {
                if let Some(n) = node {
                    if data < n.data {
                        Self::insert_recurse(&mut n.left, data);
                    } else if data > n.data {
                        Self::insert_recurse(&mut n.right, data);
                    }
                }
            }
        }

        fn remove_recurse(node: &mut Option<Box<Node<T>>>, data: T) -> Option<Box<Node<T>>> {
            let Some(mut slot) = node.take() else {
                return None; // Didn't find a node
            };

            if data < slot.data {
                slot.left = Self::remove_recurse(&mut slot.left, data);
            } else if data > slot.data {
                slot.right = Self::remove_recurse(&mut slot.right, data);
            } else {
                //Found the node, process removal
                // No children

                if slot.right.is_none() {
                    //Left child
                    return slot.left.take();
                }
                if slot.left.is_none() {
                    //Right child
                    return slot.right.take();
                } else {
                    let successor = Self::find_min_sucessor(&mut slot.right).unwrap();
                    slot.data = successor.data;
                }
            }
            Some(slot)
        }

        fn find_min_sucessor(node: &mut Option<Box<Node<T>>>) -> Option<Box<Node<T>>> {
            if let Some(slot) = node {
                if slot.left.is_none() {
                    let mut min = node.take().unwrap();
                    *node = min.right.take();
                    return Some(min);
                } else {
                    return Self::find_min_sucessor(&mut slot.left);
                }
            }
            return None;
        }

        fn search_recurse(node: &Option<Box<Node<T>>>, data: T) -> Option<&T> {
            if let Some(slot) = node {
                if slot.data == data {
                    return Some(&slot.data);
                } else if slot.data < data {
                    Self::search_recurse(&slot.left, data);
                } else {
                    Self::search_recurse(&slot.right, data);
                }

                return None;
            } else {
                return None; // Didn't find node, return None
            }
        }

        fn in_order_traversal_recurse(node: &Option<Box<Node<T>>>) {
            if let Some(slot) = node {
                Self::in_order_traversal_recurse(&slot.left);
                dbg!("Tree Item: {:?}", &slot.data);
                Self::in_order_traversal_recurse(&slot.right);
            }
        }
    }
}
