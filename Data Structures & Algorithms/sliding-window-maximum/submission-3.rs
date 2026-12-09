impl Solution {
    pub fn max_sliding_window(nums: Vec<i32>, k: i32) -> Vec<i32> {
        use std::collections::VecDeque;
        let k = k as usize;
        let mut window: VecDeque<usize> = nums
            .iter().take(k).enumerate()
            .fold(VecDeque::new(), |mut a, (i, &b)| {
                while let Some(back) = a.back() && nums[*back] < b { 
                    a.pop_back();
                }

                a.push_back(i);
                a
            });

        let mut res = vec![nums[*window.front().unwrap()]];
        
        let mut l = 0; 
        for r in k..nums.len() {
            if let Some(front) = window.front() && *front == l {
                window.pop_front();
            }

            while let Some(back) = window.back() && nums[*back] < nums[r] { 
                window.pop_back();
            }

            window.push_back(r);

            res.push(nums[*window.front().unwrap()]);
            l += 1;
        }

        res
    }
}
