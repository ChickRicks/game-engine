---
status: Em andamento
criado: 2026-10-31
modificado: 2026-12-23
autor: ChickRicks
tipo:
  - aprendizado
---
# Traits

## Resumo
Traits são feitos pra criar comportamentos esperados para estruturas diferentes. Pra criar um trait: `trait NomeTrait{}`. Pra um impl usar um impl, usa `impl NomeTrait for NomeStruct/NomeEnum{}`. Variáveis genéricas podem receber o valor do trait na estrutura vista em generics, apenas incluindo o nome da trait na estrutura `<T: NomeTrait/regra, ...>`.

## Conteúdo
- Traits definem como certos dados devem se comportar, em questões de operações, prints, etc.
- Ela consegue definir funções que podem ser montadas diferentes para cada estrutura diferente.
- Para criar um trait, usa a estrutura `trait NomeTrait{}` (veja código 1).
- Para usar em um impl, usa a estrutura `impl NomeTrait for NomeStruct/NomeEnum{}`, implementando assim a função da trait para funcionar na struct/enum (veja código 1).
- No trait, pode-se colocar um comportamento padrão caso uma implementação específica não crie uma funcionalidade própria, apenas a cite como traço possível (veja código 2).
- Traits também podem chamar funções da própria trait, mas elas precisam ser declaradas de alguma forma (veja código 3).
- Traits podem ser usadas como entregas de função, fazendo com que a função possa receber valores pertencentes a trait, e, principalmente, pode criar as regras no qual variáveis genéricas de funções sigam as regras da trait (veja código 4).
- Caso queira que as variáveis possam respeitar mais de uma regra, usa a estrutura `<T: regra1 + regra2 + ...,...>` ou, com a estrutura completa da função, `fn foo<T,U,...>() where T: regra1 + regra2 + ..., U: regra3 + regra4 + ...{}` sendo que `regraN` pode ser regras criadas por traits ou do próprio Rust (veja código 5).

## Descoberta de testes
- Caso crie um impl de um trait para uma estrutura que o aceita, as funções devem receber os mesmos tipos de parâmetros que o trait possuir, incluindo o retorno da função, mas pode trocar os nomes (veja código 6).

## Códigos relacionados
Código 1:
```rust hl_lines="1-3 10-14 21-28 37" linenums="1"
pub trait TesteTrait1{ // pub é para uso fora de arquivo, significando que variáveis fora do arquivo que monta o trait podem usar. funciona com outras variáveis também
	fn teste_1(&self) -> i32;
}

struct TesteS1{
	x:i32,
	y:u32
}

impl TesteTrait1 for TesteS1{
	fn teste_1(&self) -> i32{
		self.x + self.y as i32
	}
}

enum TesteE1{
	X(i32),
	Y(u32)
}

impl TesteTrait1 for TesteE1{
	fn teste_1(&self) -> i32{
		match self {
			TesteE1::X(var) => return *var,
			TesteE1::Y(var) => return *var as i32,
		}
	}
}

fn main(){
	let z = TesteS1{
		x: -10,
		y: 20,
	};
	let w = TesteE1::X(8);
	let v = TesteE1::Y(10);
	println!("{} {} {}",z.teste_1(),w.teste_1(),v.teste_1()); // printa na tela 10 8 10\n
}
```
Código 2:
```rust hl_lines="1-5 17-24 35" linenums="1"
pub trait TesteTrait2{
fn mais10(&self) -> i32{
	return 10;
	}
}

struct TesteS2{
	x: i32,
	y: i32
}

struct TesteS3{
	x: i32,
	y: i32
}

impl TesteTrait2 for TesteS2{ // Isso faz com que o que for feito em TesteTrait2 será aplicável em TesteS2, mesmo que não chame nada.
}

impl TesteTrait2 for TesteS3{
	fn mais10(&self) -> i32{
		return self.x + self.y + 10;
	}
}

fn main(){
	let z = TesteS2{
		x: -10,
		y: 20,
	};
	let w = TesteS3{
		x: -10,
		y: 20,
	};
println!("{} {}",z.mais10(),w.mais10()); // printa 10 20\n
}
```
Código 3:
```rust hl_lines="3-5 25" linenums="1"
trait TesteTrait3{
	fn func1(&self) -> String;
	fn func2(&self) -> String{
		return format!(" {} + algo",self.func1());
	}
}

struct TesteS4{
	x: String,
	y: i32
}

impl TesteTrait3 for TesteS4{
	fn func1(&self) -> String{
		return format!("{} {}",self.x,self.y); // já que não possui uma função pré-montada para func2 chamar, precisa criar para poder funcionar o trait
	}

}

fn main(){
	let z = TesteS4{
		x: "String teste".to_string(),
		y: -20
	};
	println!("{}",z.func2());
}
```
Código 4:
```rust hl_lines="19-21 23-25" linenums="1"
trait TesteTrait4{
	fn func1(&self,var:i32) -> i32;
}

enum TesteE2{
	X(i32),
	Y(i32,i32)
}

impl TesteTrait4 for TesteE2{
	fn func1(&self,var:i32) -> i32{
		match self{
			TesteE2::X(val) => return var + val, 
			TesteE2::Y(val1,val2) => return var + val1 - val2
		}
	}
}

fn teste1(item: &impl TesteTrait4) -> i32{
	return item.func1(10);
}

fn teste2<T: TesteTrait4>(item1: &T,item2: &T) -> i32{
	return item1.func1(10) + item2.func1(10);
}

fn main(){
	let z = TesteE2::X(10);
	let w = TesteE2::Y(8,20);
	println!("{} {}",teste1(&z),teste2(&z,&w));
}
```
Código 5:
```rust hl_lines="21-31" linenums="1"
use std::fmt::Display; // Implementação de display

trait TesteTrait5{
	fn func(&self) -> i32;
}

enum TesteE3{
	X,
	Y
}

impl TesteTrait5 for TesteE3{
	fn func(&self) -> i32{
		match self {
			TesteE3::X => return 1,
			TesteE3::Y => return 2
		}
	}
}

fn funcao1<T: TesteTrait5 + Display>(var:T){
	println!("{}",var.func()); // Aqui teria que obedecer Display (dado que tem que substituir o {}) e o trait criado.
}
fn funcao2<T,U>(var1:T,var2:U)
where
T: Display + TesteTrait5,
U: Display + Copy
	{
	let x = var2;
	println!("{} {} {}",var1,var2,x);
}
```
Código 6:
```rust hl_lines="2 11-14" linenums="1"
trait TesteTrait6{
	fn funcao(&self,var1:i32){}
}

enum TesteE4{
	X,
	Y(i32)
}

impl TesteTrait6 for TesteE4{
	// fn funcao(&self) - Inválido: sem o var1.
	// fn funcao(&self,var1:i32,var2:i32) - Inválido: possui mais parâmetros que o esperado
	// fn funcao(&self,var1:i32) -> i32 - Inválido: a função original não retorna valor.
	fn funcao(&self,var:i32) {
		match self{
			TesteE4::Y(val) => var + val,
			_ => 1
		};
	}
}
```
## Links externos relacionados
[RustBook Traits](https://doc.rust-lang.org/stable/book/ch10-02-traits.html)

## Links
- 👈 **Anterior:** [Generics](13-Generic.md)
- ➡️ **Próximo:** [Lifetimes](15-Lifetimes.md)
