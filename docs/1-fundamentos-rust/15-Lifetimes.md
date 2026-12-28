---
status: Pendente
criado: 2026-12-24
modificado: 2026-12-28
autor: ChickRicks
tipo:
  - aprendizado
---
# 15-Lifetimes

## Resumo
<!-- Descreva brevemente o objetivo deste tópico -->

## Conteúdo
- Naturalmente, o lifetime de uma referência é implícita ao escopo que está, porém é possível criar lifetimes genéricos para referências, fazendo com que algumas referências tenham lifetimes diferentes do esperado.
- Para criar uma referência com comportamento de lifetime similar estática em uma função, usa a estrutura `fn nomeFuncao(foo: &'nome bar,...) -> &'nome bar`, sendo `bar` a variável a ser referenciada (veja código 1).
- Para criar uma referência com comportamento de lifetime similar mutável, usa a estrutura `&'nome mut foo`, sendo `foo` a variável a ser referenciada.
- Usar a estrutura de lifetime faz com que ele use o escopo mais fechado/dentro possível, fazendo com que variáveis de retorno tenha o lifetime do menor escopo possível (veja código 2).
- Em Rust, o compilador possui 3 regras para lidar de forma previsível os lifetimes (chamado de lifetime elision rules). Caso não obedeça uma das 3 regras, ele retorna erro:
	- O compilador aplica a cada valor vindo de uma referência um lifetime diferente.
	- Caso possua apenas um valor com lifetime na entrada, o valor de saída terá seu valor de lifetime.
	- Caso possua um `&self` nos parâmetros de entrada da função, o lifetime das saídas terá o mesmo lifetime do valor self.
- Criar lifetimes específicos exige melhor estudo da função em questão, caso algo na função precise de um lifetime de uma variável em específico ou evitar que o lifetime de algum valor mais interno atrapalhe o resultado.
- Para criar um lifetime genérico para uma struct, além de ter que preencher o lifetime para todos os parâmetros internos que são referências, usa a estrutura `struct NomeStruct<'nome1,'nome2,...> {foo1: &'nomeN bar1,foo2: &'nomeN bar2,...}`, sendo `'nomeN` a anotação do lifetime (veja código 3).
- Para criar um lifetime genérico para um impl, usa a mesma estrutura de genéricos: `impl NomeImpl<'nome1, 'nome2,...>{...}`, onde `'nomeN` é a anotação do lifetime (veja código 4).
- Existe um lifetime que implica ser do escopo global do código rust, possuindo a anotação `'static` (veja código 5).

## Descoberta de testes

## Códigos relacionados
Código 1:
```rust hl_lines="1-2" linenums="1"
fn longest<'a>(s1: &'a str,s2: &'a str) -> &'a str{ // aqui a string slice resultante terá lifetime iigual aos valores de entrada da função.
	if s1.chars().count() > s2.chars().count() {return s1;} else {return s2;}
}
/*
fn shortest(s1: &str,s2: &str) -> &str{
	if s1.chars().count() > s2.chats().count() {return s2;} else {return s1;}
}
Existe um problema nessa função ligado a lifetimes: a &str resultado não sabe se recebe o valor de lifetime de s1 ou de s2, tornando imprevisível o resultado (pode virar escopo global até virar escopo da função unicamente sem nenhuma certeza).
*/
fn main(){
	let x = "fusduyvsduyv";
	let y = "Definitivamente a maior string slice";
	println!("{}",longest(x,y));
}
```
Código 2:
```rust hl_lines="" linenums="1"
fn shortest<'a>(s1: &'a str,s2: &'a str) -> &'a str{
	if s1.chars().count() > s2.chars().count() {return s2;} else {return s1;}
}

fn main(){
	let x = "Texto1";
	{
		let y = "Texto2";
		let result1 = shortest(x,y);
		println!("{}",result1);
	}
	let result2;
	{
		let z
	}
}
```
## Links externos relacionados

## Links
- 👈 **Anterior:** [Traits](14-Traits.md)
- ➡️ **Próximo:** [Smart Pointers](16-Smart-pointers)
