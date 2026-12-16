---
status: Pendente
criado: 2026-12-15
modificado: 2026-12-15
autor: ChickRicks
tipo:
  - aprendizado
---
# 13-Generic

## Resumo
<!-- Descreva brevemente o objetivo deste tópico -->

## Conteúdo
- Em rust, existe formas de criar funções, variáveis ou o que for aplicado com um tipo genérico, sem tipo estabelecido.
- Uma de suas utilidades seria para reduzir funções similares que recebem tipos diferentes de valor.
- Para generalizar um valor, usa uma estrutura de, em funções, `fn nome_funcao<T, U, ...>(foo1: T,foo2: U,...) -> (T, U, ...)`, sendo `T`, `U` ou qualquer outro nome possíveis nomes para valores genéricos (veja código 1).
- Para generalizar em structs, usa a estrutura `struct nomeStruct<T, U, ...> {foo1: bar1, foo2: bar2,...}`, sendo `barN` qualquer tipo de valor, incluindo os genéricos (veja código 2).
- Durante a declaração de uma variável que contenha generic, caso possua repetição do tipo genérico, ele terá o mesmo tipo para aquela instâjncia (veja código 3).

## Descoberta de testes

## Códigos relacionados
Código 1:
```rust hl_lines="1 7" linenums="1"
fn Teste1<T: std::fmt::Display>(var1:T,var2:String) -> String{ // std::fmt foi usado para limitar o tipo de generic que pode receber (nesse caso, os compatíveis com display).
	return(format!("{}{}"),var2,var1);
}
fn main(){
	println!("{} {}",Teste1(1,"String".to_string()),Teste1(2.5,"Segunda string".to_string())); //printa String1 Segunda string2.5\n
}

```
Código 2:
```rust hl_lines="2-6 8-9 13-14" linenums="1"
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
	}
	let v = Teste2{
		x: 10 as u32,
		y: 9.6 as f32,
		z: 10
	}
}
```
Código 3:
```rust hl_lines="" linenums="1"
fn main(){
	struct Teste3<T>{
		x:T,
		y:T
	}
	let z = Teste3{
		x:10.0,
		y: 8.0
	}
	/* let w = Teste3{
		x:10,
		y: 9.8
	} - Inválido: declarando 2 tipos diferentes de valor que eram pra ser iguais. */
}
```
## Links externos relacionados

## Links
- 👈 **Anterior:** [Impls](12-Impl.md)
- ➡️ **Próximo:** [Traits](14-Traits.md)
