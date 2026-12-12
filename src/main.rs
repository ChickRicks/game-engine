fn main(){
	let mut result: f64 = 0.0;
	let mut i: f64 = 1.0;
	while i < 1000000.0{
		result += 1.0/(i as f64);
		i += 1.0;
	};
	println!("{}",result);
	teste();
}
fn teste() -> i32{
	return 10;
}