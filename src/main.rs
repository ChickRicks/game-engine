fn main(){
    let mut v = Vec::new();
    println!("{} {}", v.len(), v.capacity()); // 0 0
    v.push(1);
    println!("{} {}", v.len(), v.capacity()); // 1 4
    v.push(2);
    v.push(3);
    v.push(4);
	println!("{} {}", v.len(), v.capacity()); // 5 8
    v.push(5); // realoca
    println!("{} {}", v.len(), v.capacity()); // 5 8
}