impl Solution {
    pub fn max_sliding_window(nums: Vec<i32>, k: i32) -> Vec<i32> {
        use std::collections::VecDeque;
        let k = k as usize;
        let mut window: VecDeque<i32> = nums
            .iter().take(k)
            .fold(VecDeque::new(), |mut a, &b| {
                while let Some(back) = a.back() && *back < b { 
                    a.pop_back();
                }

                a.push_back(b);
                a
            });

        let mut res = vec![*window.front().unwrap()];
        
        let mut l = 0; 
        for r in k..nums.len() {
            if let Some(front) = window.front() && *front == nums[l] {
                window.pop_front();
            }

            while let Some(back) = window.back() && *back < nums[r] { 
                window.pop_back();
            }

            window.push_back(nums[r]);

            res.push(*window.front().unwrap());
            l += 1;
        }

        res
    }
}
