---
status: Em andamento
criado: 2026-12-13
modificado: 2026-12-15
autor: ChickRicks
tipo:
  - aprendizado
---
# 12-Impls

## Resumo
Para criar um impl, usa a estrutura `impl NomeStruct/NomeEnum{}`. Para criar métodos internos, usa a estrutura similar com funções: `fn foo(self || &self || &mut self,foo1,...){}`. Para chamar métodos do impl usa `foo.nomeMetodo`, sendo `foo` uma struct/enum.

## Conteúdo
- Impls são regras que structs e enums podem seguir (como funções próprias). Impls tendem a usar `self`, a struct/enum chamada.
- Impls são ótimos para categorizar funções específicas ligadas a uma struct/enum.
- Para criar um impl, usa a estrutura `impl NomeStruct/NomeEnum{}`, tornando o que tiver interno ao impl usável a todas instâncias da struct/enum citada (veja código 1).
- Para chamar os métodos do impl, assumindo uma instância da struct/enum, usa a estrutura `foo.nome_impl(foo1,foo2,...)`, sendo `nome_impl` a função criada no impl, e `fooN` os valores da função, caso necessário (o impl já implica que a struct/enum está incluso) (veja código 1).
- Impls também podem aceitar constantes, sendo internas deles. Para chamar as constantes para as funções internas, usa a estrutura `Self::FOO`, sendo `FOO` o nome da constante (veja código 2).
- Funções que recebem mais de um valor funcionam similar a funções: `fn foo(foo1: bar1,foo2: bar2,...)`, além do próprio `&self` (veja código 3).
- Pode existir mais de um impl para a mesma struct/enum, ambos são funcionais (veja código 4).
- `self` possui 3 formas diferentes: `self` que passa ele mesmo, e transfere domínio caso a variável seja do tipo, `&self` que é uma referência imutável do original, e `&mut self` que é uma referência mutável do original.

## Descoberta de testes
- Há necessidade de funções dentro de impls conterem `&self` para ser chamado na estrutura `foo.NomeImpl(...)`, para chamar função sem `&self` precisa chamar como `nome::funcao(...)`, sem chamar uma variável que contenha o valor (veja código 5).

## Códigos relacionados
Código 1
```rust hl_lines="9-21 28-29" linenums="1"
struct Teste1 {
	x: i32,
	y: i32
}
enum Teste2 {
	X,
	Y
}
impl Teste1{
	fn mult(&self) -> i32{
		self.x * self.y
	}
}
impl Teste2{
	fn switch(&mut self){
		*self = match self {
			Teste2::X => Teste2::Y,
			Teste2::Y => Teste2::X,
		}
	}
}
fn main(){
	let z = Teste1{
		x: 10,
		y: -2,
	};
	let mut w = Teste2::Y;
	println!("{}", z.mult()); // Printa -20\n.
	w.switch(); // Troca o valor de w para x.
}
```
Código 2:
```rust hl_lines="6" linenums="1"
struct Teste3{
	x: u32,
	y: u32
}
impl Teste3{
	const Z: u32 = 10;
	fn mais10(&self) -> u32{
		self.x + self.y + Self::Z
	}
}
fn main(){
	let w = Teste3{
		x: 2,
		y: 9,
	};
	println!("{}", w.mais10()); // Printa 21\n
}
```
Código 3:
```rust hl_lines="6 16" linenums="1"
enum Teste4{
	X(i32),
	Y(i32, i32)
}
impl Teste4 {
	fn mult(&self, z: i32) -> i32{
		match self {
			Teste4::X(valor) => return valor * z,
			Teste4::Y(valor1, valor2) => return valor1 * valor2 * z
		}	
	}
}
fn main(){
	let w = Teste4::X(8);
	let v = Teste4::Y(2, -2); 
	println!("{} {}", w.mult(10), v.mult(5)); // Printa 80 -20\n
}
```
Código 4:
```rust hl_lines="5-14" linenums="1"
struct Teste5{
	x: String,
	y: String
}
impl Teste5{
	fn print(&self){
		println!("{} {}", self.x, self.y);
	}
}
impl Teste5{
	fn conc(&self) -> String{
		return format!("{}{}", self.x, self.y);
	}
}
fn main(){
	let z = Teste5{
		x: "String1".to_string(),
		y: "String2".to_string(),
	};
	z.print(); // Printa String1 String2\n
	println!("{}",z.conc()); // Printa String1String2\n
}
```
Código 5:
```rust hl_lines="6 12-13" linenums="1"
enum Teste6{
	X,
	Y
}
impl Teste6{
	fn funcao(){
		println!("");
	}
}

fn main(){
	let z = Teste6::X;
	Teste6::funcao(); // Printa \n
	//z.funcao(); - Inválido: chama funcao() que não possui &self.
	// retorna warning de unused_variables e dead_code (z não foi usado, nem o valor Y de Teste6).
}
```
## Links externos relacionados
- [Rustbook methods](https://doc.rust-lang.org/stable/book/ch05-03-method-syntax.html)
## Links
- 👈 **Anterior:** [Options](Estruturas-de-dados/Option.md)
- ➡️ **Próximo:** [Generics](13-Generic.md)