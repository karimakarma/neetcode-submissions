use std::collections::HashMap;

struct TimeMap {
    map: HashMap<String, Vec<(i32, String)>>
}

impl TimeMap {
    fn new() -> Self { 
        TimeMap {
            map: HashMap::new()
        }
    }

    fn set(&mut self, key: String, value: String, timestamp: i32) {
        self.map.entry(key).or_default().push((timestamp, value));
    }

    fn get(&self, key: String, timestamp: i32) -> String {
        let Some(v) = self.map.get(&key) else { return String::new() };

        let mut l = 0isize;
        let mut r = v.len() as isize - 1;
        let mut res = String::new();
        while l <= r {
            let mid = (l + r) / 2;
            let (k, s) = &v[mid as usize];

            if *k == timestamp {
                return s.clone();
            }
            
            if *k > timestamp {
                r = mid - 1;
            } else {
                l = mid + 1;
                res = s.clone();
            }
        }

        res
    }
}
