---
status: Em andamento
criado: 2026-12-15
modificado: 2026-12-15
autor: ChickRicks
tipo:
  - aprendizado
---
# Generics

## Resumo
Pode colocar tipos genéricos para chamados de função, structs, enums, impls, entre outros usos que pede tipos de valor. Para chamar, usa a estrutura geral de `nome<T, U, ...>`.

## Conteúdo
- Em Rust, existe formas de criar funções, variáveis ou o que for aplicável com um tipo genérico, sem tipo estabelecido.
- Uma de suas utilidades seria para reduzir funções similares que recebem tipos diferentes de valor.
- Para generalizar um valor, usa uma estrutura de, em funções, `fn nome_funcao<T, U, ...>(foo1: T,foo2: U,...) -> (T, U, ...)`, sendo `T`, `U` ou qualquer outro nome possíveis nomes para valores genéricos (veja código 1).
- Para generalizar em structs, usa a estrutura `struct nomeStruct<T, U, ...> {foo1: bar1, foo2: bar2,...}`, sendo `barN` qualquer tipo de valor, incluindo os genéricos (veja código 2).
- Generics também podem ser usado em enums e traits, com estruturas similares aos citados. Em enum: `enum NomeEnum<T, U, ...>{foo1(T),foo2(U),...}`, e em impl `impl NomeStruct/NomeEnum<T, U, ...>{}` (veja código 3).
- Durante a declaração de uma variável que contenha generic, caso possua repetição do tipo genérico, ele terá o mesmo tipo para aquela instância (veja código 4).

## Descoberta de testes

## Códigos relacionados
Código 1:
```rust hl_lines="1 6" linenums="1"
fn teste1<T: std::fmt::Display>(var1:T,var2:String) -> String{ // std::fmt foi usado para limitar o tipo de generic que pode receber (nesse caso, os compatíveis com display). Mais detalhes em Traits.
	return format!("{} {}",var2,var1);
}

fn main(){
	println!("{} {}",teste1(1,"String".to_string()),teste1(2.5,"Segunda string".to_string())); //printa String1 Segunda string 2.5\n
}
```
Código 2:
```rust hl_lines="2-6 8-9 13-14" linenums="1"
fn main(){
	struct Teste2<T,U>{
		x: T,
		y: U,
		z: i32
	}
	let w = Teste2{
		x: 1.0,
		y: "String".to_string(),
		z: -2
	};
	let v = Teste2{
		x: 10 as u32,
		y: 9.6 as f32,
		z: 10
	};
}
```
Código 3:
```rust hl_lines="1-4 7-12 18-20" linenums="1"
enum Teste3<T, U>{
	X(T),
	Y(U),
	Z(T,U)
}

impl<T: std::fmt::Display,U: std::fmt::Display> Teste3<T, U>{ // std::fmt foi usado para limitar o tipo de generic que pode receber (nesse caso, os compatíveis com display). Mais detalhes em Traits.
	fn teste<P: std::fmt::Display>(&self,val:P){
		match self {
		Teste3::X(var) => println!("Printa {} + {}", val, var),
		Teste3::Y(var) => println!("Printa {} + {}",val, var),
		Teste3::Z(var1, var2) => println!("Printa {} + {} + {}",val, var1, var2)
		}
	}
}

fn main(){
	let x: Teste3<i32, String> = Teste3::X(10);
	let y: Teste3<u32, i32> = Teste3::Y(9);
	let z = Teste3::Z("String".to_string(),-10);
	x.teste("aaaa");
	y.teste(90);
	z.teste("printa".to_string());
}
```
Código 4:
```rust hl_lines="2-4 10-13" linenums="1"
fn main(){
	struct Teste4<T>{
		x:T,
		y:T
	}
	let z = Teste4{
		x:10.0,
		y: 8.0
	};
	/* let w = Teste4{
		x:10,
		y: 9.8
	}; - Inválido: declarando 2 tipos diferentes de valor que eram pra ser iguais. */
}
```
## Links externos relacionados

## Links
- 👈 **Anterior:** [Impls](12-Impl.md)
- ➡️ **Próximo:** [Traits](14-Traits.md)
