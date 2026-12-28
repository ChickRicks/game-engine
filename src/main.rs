fn shortest<'a>(s1: &'a str,s2: &'a str) -> &'a str{
	if s1.chars().count() > s2.chars().count() {return s2;} else {return s1;}
}

fn main(){
	let x = "Texto1";
	{
		let y = "Texto2";
		let result = shortest(x,y);
		println!("{}",result);
	}
}