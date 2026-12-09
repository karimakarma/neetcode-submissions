from collections import Counter
class Solution:
    def minWindow(self, s: str, t: str) -> str:  
        if len(t) > len(s):
            return ""
        
        template = Counter(t)
        window = {}

        have = 0
        need = len(template)

        res = -1, -1
        length = len(s) + 1

        l = 0
        for r in range(len(s)):
            c = s[r]
            window[c] = window.get(c, 0) + 1

            if c in template and window[c] == template[c]:
                have += 1
            
            while have == need:
                if r - l + 1 < length:
                    res = l, r
                    length = r - l + 1
                
                window[s[l]] -= 1
                if s[l] in template and window[s[l]] < template[s[l]]:
                    have -= 1
                l += 1
        
        l, r = res
        return s[l:r+1]