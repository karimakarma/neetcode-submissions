use std::rc::Rc;
use std::cell::RefCell;

impl Solution {
    pub fn invert_tree(root: Option<Rc<RefCell<TreeNode>>>) -> Option<Rc<RefCell<TreeNode>>> { 
        root.map(|node| { 
            let node = node.borrow();

            Rc::new(RefCell::new(TreeNode {
                val: node.val,
                left: Self::invert_tree(node.right.clone()),
                right: Self::invert_tree(node.left.clone()) 
            }))
        })
    }
}
