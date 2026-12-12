type Node struct { 
	val int
	next *Node
}

func NewNode(val int) *Node {   
	return &Node { val: val, next: nil }
}

type LinkedList struct {
	head, tail *Node 
	size int
}

func NewLinkedList() *LinkedList { 
	return &LinkedList { head: nil, tail: nil, size: 0 }
}

func (ll *LinkedList) Get(index int) int {
	i := ll.head
	for index > 0 && i != nil {
		i = i.next
		index -= 1
	}

	if i != nil { 
		return i.val
	} else {
		return -1
	}
}

func (ll *LinkedList) InsertHead(val int) {
	ll.size += 1

	node := NewNode(val)
	if ll.head == nil {
		ll.head = node
		ll.tail = ll.head
		return
	}

	node.next = ll.head
	ll.head = node
}

func (ll *LinkedList) InsertTail(val int) { 
	ll.size += 1

	node := NewNode(val)
	if ll.head == nil {
		ll.head = node
		ll.tail = ll.head
		return
	}

	ll.tail.next = node
	ll.tail = node
}

func (ll *LinkedList) Remove(index int) bool {
	if ll.size == 0 || index >= ll.size || index < 0 {
		return false
	} 

	if index == 0 {
		ll.head = ll.head.next
		return true
	}

	i := ll.head
	for index > 1 { 
		i = i.next
		index -= 1
	}

	if index == ll.size - 1 {
		i.next = nil
		ll.tail = i
		return true
	}

	i.next = i.next.next
	return true
}

func (ll *LinkedList) GetValues() (res []int) {
	i := ll.head
	for i != nil {
		res = append(res, i.val)
		i = i.next
	}

	return
}
