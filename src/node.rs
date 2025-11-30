pub mod node {

    #[derive(Debug)]
    pub struct Node<T: PartialOrd> {
        pub left: Option<Box<Node<T>>>,
        pub right: Option<Box<Node<T>>>,
        pub data: T,
    }

    impl<T: PartialOrd + std::fmt::Debug> Node<T> {
        pub fn new(data: T) -> Node<T> {
            Node {
                left: None,
                right: None,
                data: data,
            }
        }
    }
}
