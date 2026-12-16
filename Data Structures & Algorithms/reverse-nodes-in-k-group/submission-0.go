func reverseKGroup(head *ListNode, k int) *ListNode {  
	dummy := &ListNode { Next: head }
	prevTail := dummy
	for {
		kth := prevTail
		for i := 0; i < k && kth != nil; i++ {
			kth = kth.Next
		}

		if kth == nil {
			break
		}

		start := prevTail.Next
		next := kth.Next

		prev := next
		curr := start
		for curr != next { 
			next := curr.Next
			curr.Next = prev
			prev = curr
			curr = next
		}

		prevTail.Next = kth
		prevTail = start
	}
	return dummy.Next
}
