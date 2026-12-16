fn main(){
	struct Teste2<T,U>{
		x:T,
		y:U,
		z:i32
	}
	let w = Teste2{
		x:1.0,
		y: "String".to_string(),
		z: -2
	};
	let v = Teste2{
		x: 10 as u32,
		y: 9.6 as f32,
		z: 10
	};
}