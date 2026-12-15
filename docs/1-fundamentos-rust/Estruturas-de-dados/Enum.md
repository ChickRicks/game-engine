---
status: Em andamento
criado: 2026-11-19
modificado: 2026-12-08
autor: ChickRicks
tipo:
  - aprendizado
---
# Enums

## Resumo
Para criar um enum, usa-se a estrutura `enum NomeEnum {foo1,foo2,...}`, sendo `fooN` o nome da variante. Variantes podem ter valores, incluindo múltiplos valores, e valores nomeados, estruturados como `foo(tipo,...)` ou `foo{nome:tipo,...}`.

## Conteúdo
- Enums possuem valores que são exclusivos entre si (direções, por exemplo).
- Para a montagem de enums evitando warnings, usa-se PascalCase.
- Para criar um enum, usa-se a estrutura `enum NomeEnum {foo1,foo2,...}`, sendo `fooN` o nome da variante (veja código 1).
- Para criar uma variável com o valor de enum, usa a estrutura `let foo = NomeEnum::fooN;` (veja código 1).
- Na criação de um enum, pode-se definir o seu tipo de variante como inteiro ou string (veja código 2).
- Além de definir suas variantes, cada variante também pode conter mais de um valor (veja código 3).
- Para chamar as variáveis que contém variantes definidas, precisa definir o que ele terá (i32 terá um número inteiro, String terá um texto,etc) na estrutura `let foo = NomeEnum::fooN(tipo de fooN,tipo de fooN_2,...)`, até cobrir os casos (veja códigos 2 e 3).
- Também tem como salvar variantes em enums que contenham nomes na estrutura `enum NomeEnum {foo1{foo1_1:bar1_1,foo1_2:bar1_2,...},foo2{foo2_1:bar2_1,foo2_2:bar2_2,...},...}`, sendo `fooN` o nome que a enum aceita, `fooN_N` o campo nomeado, e `barN_N` o seu tipo de valor (veja código 4).
- Para chamar seu valor, usa a estrutura `let foo = NomeEnum::fooN{fooN_1:bar1_1,fooN_2:bar2,...}`, sendo `fooN` o nome do valor de enum, `fooN_N` o nome dos campos e `barN_N` o valor vindo do tipo (veja código 4).
- Enums foram montados para funcionar bem com a condicional `match`, dado que `match` não necessita de booleana, diferente de `if`.
- Como match é exaustivo (busca se todas as opções possíveis estão inclusas), caso esteja acontecendo uma comparação com enum, ele consegue avaliar se todos os casos do enum comparado estão dentro dele (mesmo que estejam agrupados no mesmo braço).
- Para usar valores que um enum possa conter, usa uma variável para cada caso específico na estrutura, dentro de match, `NomeEnum::tipo(foo1,foo2,...) => ...`, e, com isso, podendo usar os valores da variante no `match` (veja código 5).

## Descoberta de testes
- Enums podem receber variantes diferentes que contém valores diferentes (`x(String)` e `y(i32)` são válidos no mesmo enum), e cada variante pode receber tipos de dado diferentes (`z(i32,u32,String)`, por exemplo) (veja códigos 2 e 3).
## Códigos relacionados
Código 1:
```rust hl_lines="2-5 7" linenums="1"
fn main(){
	enum Teste1 {
		x,
		y,
		z,
	}
	let w = Teste1::y;
}
```
Código 2:
```rust hl_lines="3-5 7" linenums="1"
fn main(){
	enum Teste2 {
		x(String),
		y(i32),
		z(bool)
	}
	let w = Teste2::x("Valor de x".to_string());
}
```
Código 3:
```rust hl_lines="3-5 7" linenums="1"
fn main(){
	enum Teste3 {
		x(i32, i32, i32),
		y(u32, u32, u32),
		z(String, String, i32)
	}
	let w = Teste3::x(10, 20, -90);
}
```
Código 4:
```rust hl_lines="5 7" linenums="1"
fn main(){
	enum Teste4 {
		x,
		y,
		z {w:String, v:bool}
	}
	let u = Teste4::z {w:"String".to_string(), v:true};
}
```
Código 5:
```rust hl_lines="15-18" linenums="1"
enum Teste5 {
	x,
	y,
	z(String)
}
fn main(){
	let w = Teste5::x;
	let v = Teste5::y;
	let u = Teste5::z("String".to_string());
	compare(w);
	compare(v);
	compare(u);
}
fn compare(valor: Teste5){
	match valor {
	Teste5::x => println!("Oi!"),
	Teste5::y => println!("Olá!"),
	Teste5::z(texto) => println!("Quem fala é {texto}"),
	// Também poderia usar {texto:?} para printar como debug (printaria, nesse caso, "String" ao invés de String)
	}
}
```
## Links externos relacionados
- [Rustbook enums](https://doc.rust-lang.org/stable/book/ch06-01-defining-an-enum.html)

## Links
- 👈 **Anterior:** [Structs](Struct.md)
- ➡️ **Próximo:** [Option](Option.md)