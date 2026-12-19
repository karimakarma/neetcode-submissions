use std::rc::Rc;
use std::cell::RefCell;

impl Solution {
    pub fn max_depth(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        fn main(root: &Option<Rc<RefCell<TreeNode>>>) -> i32 {  
            match root {
                None => 0,
                Some(node) => {
                    let node = node.borrow();

                    1 + main(&node.left).max(main(&node.right))
                }
            }
        }

        main(&root)
    }
}
