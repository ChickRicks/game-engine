fn main(){
	struct Teste {
		x: u32,
		y: u32,
		z: String
	}
	let u = Teste {
		x: 10,
		y: 20,
		z: "true".to_string()
	};
	let v = Teste {
		x: 20,
		..u
	};
}