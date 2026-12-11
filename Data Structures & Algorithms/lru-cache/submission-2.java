
class LRUCache {
    final Node head = new Node(0, 0);
    final Node tail = new Node(0, 0);
    Map<Integer, Node> map;
    int capacity; 

    class Node {
        int key; 
        int val; 
        Node prev;
        Node next;

        public Node(int key, int val) {
            this.key = key;
            this.val = val;

            this.prev = null;
            this.next = null;
        }
    }

    public LRUCache(int capacity) { 
        this.capacity = capacity;
        map = new HashMap(this.capacity);
        head.next = tail;
        tail.prev = head;
    }

    void remove(Node node) {
        Node nxt = node.next;
        Node prv = node.prev;

        nxt.prev = prv;
        prv.next = nxt;
    }

    void push(Node node) {
        Node prv = this.tail.prev;

        node.prev = prv;
        node.next = this.tail;

        prv.next = node;
        this.tail.prev = node;
    }
    
    public int get(int key) {
        Node node = this.map.get(key);

        if (node == null) {
            return -1;
        }

        this.remove(node);
        this.push(node);

        return node.val;
    }
    
    public void put(int key, int value) {  
        Node curr = this.map.get(key);
        if (curr != null) { 
            curr.val = value;
            this.remove(curr);
            this.push(curr);
            return;
        } 

        if (this.map.size() == this.capacity) {
            Node node = this.head.next;
            this.map.remove(node.key);
            this.remove(node);
        }

        Node node = new Node(key, value);
        this.push(node); 
        this.map.put(key, node);
    }
}
