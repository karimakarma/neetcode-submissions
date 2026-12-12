// Definition for singly-linked list.
// #[derive(PartialEq, Eq, Clone, Debug)]
// pub struct ListNode {
//     pub val: i32,
//     pub next: Option<Box<ListNode>>,
// }
//
// impl ListNode {
//     #[inline]
//     pub fn new(val: i32) -> Self {
//         ListNode { next: None, val }
//     }
// }

impl Solution {
    pub fn merge_k_lists(mut lists: Vec<Option<Box<ListNode>>>) -> Option<Box<ListNode>> {
        if lists.is_empty() { return None }

        fn merge(
            mut l1: Option<Box<ListNode>>, 
            mut l2: Option<Box<ListNode>>
        ) -> Option<Box<ListNode>> {
            let mut dummy = ListNode::new(0);
            let mut i = &mut dummy;
            while l1.is_some() && l2.is_some() {
                if l1.as_ref().unwrap().val < l2.as_ref().unwrap().val {
                    let next = l1.as_mut().unwrap().next.take();
                    i.next = l1.take();
                    l1 = next;
                } else {
                    let next = l2.as_mut().unwrap().next.take();
                    i.next = l2.take();
                    l2 = next;
                }

                i = i.next.as_mut().unwrap();
            }

            if l1.is_some() {
                i.next = l1.take();
            } 
            
            if l2.is_some() {
                i.next = l2.take();
            }

            dummy.next
        }

        loop {
            let mut res = Vec::new();

            let mut i = lists.into_iter();
            loop {
                match (i.next(), i.next()) {
                    (Some(l1), Some(l2)) => res.push(merge(l1.clone(), l2.clone())),
                    (Some(l1), None) => res.push(l1),
                    _ => break
                }
            }

            lists = res;
            if lists.len() == 1 {
                break;
            }
        }

        lists.pop().unwrap()
    }
}
