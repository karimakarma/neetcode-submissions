impl Solution {
    pub fn find_median_sorted_arrays(mut a: Vec<i32>, mut b: Vec<i32>) -> f64 {
        if a.len() > b.len() {
            std::mem::swap(&mut a, &mut b);
        }

        let len = a.len() + b.len();
 
        let mut l = 0;
        let mut r = a.len();
        while l <= r { 
            let l1 = (l + r) / 2;
            let l2 = len/2 - l1;

            let left1 = if l1 == 0 { i32::MIN } else { a[l1 - 1] };
            let left2 = if l2 == 0 { i32::MIN } else { b[l2 - 1] };

            let right1 = if l1 == a.len() { i32::MAX } else { a[l1] };
            let right2 = if l2 == b.len() { i32::MAX } else { b[l2] };

            if left1 <= right2 && left2 <= right1 {
                return if len % 2 == 0 {
                    (left1.max(left2) + right1.min(right2)) as f64 / 2.0
                } else {  
                    right1.min(right2) as f64
                }
            }

            if left1 > right2 { 
                r = l1 - 1;
            } else {
                l = l1 + 1;
            }
        }

        unreachable!()
    }
}
