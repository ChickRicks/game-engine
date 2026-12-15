---
status: Em andamento
criado: 2026-11-02
modificado: 2026-11-14
autor: ChickRicks
tipo:
  - aprendizado
---
# Arrays

## Resumo
Guarda múltiplos valores de mesmo tipo, usando `let foo = [bar1,bar2,...];`. Possui tamanho fixo na criação. Chama os valores com `foo[n]`, sendo que n começa em 0. Pode ver o tamanho usando `.len()`. Também pode-se printar a array inteira, usando `println!("{:?}",array);`.

## Conteúdo
-  Arrays são uma estrutura de dados que guardam múltiplos valores de mesmo tipo, e seu tamanho é fixo.
- Para criar uma array, usa a estrutura `let foo = [bar1,bar2,...];` (veja código 1).
- Assim como outras variáveis, pode ser mutável, tornando os valores dentro da array mutáveis (veja código 1).
- Para chamar um valor de uma array, usa a estrutura `foo[n]`, sendo que n começa em 0 e vai até tamanho - 1, gerando panic ao tentar fazer fora desse escopo (veja código 1).
- Para criar uma variável de tipo array com tipo explícito, usa a estrutura `let foo: [foo1;foo2] = [bar1,bar2,...]`, sendo `foo1` o tipo do valor que a array guarda, e `foo2` a quantidade de elementos (veja código 2).
- Pode inicializar os elementos de array com o mesmo valor usando a estrutura `[foo1;foo2]`, sendo `foo1` o valor a inicializar, e `foo2` quantos valores da array serão inicializados dessa forma (veja código 2).
- Pode-se ver o tamanho de uma array usando o comando `foo.len()`, retornando o total de valores (veja código 3).
- Um laço `for` aceita variáveis arrays, iterando por cada valor da array (veja código 4).
- Existe uma forma de printar uma array inteira, usando `{:?}` (veja código 5).

## Descoberta de testes
- Usar um `for` para printar os valores da array não move os valores da array de valores simples/copy, mas move os valores complexos/move (veja código 6).
- Mesmo criando com tipo explícito, a array tem que ter todos os seus valores inicializados (declarados desde o início) para que possa modificar valores individuais (veja código 7).
## Códigos relacionados
Código 1:
```rust hl_lines="2-5" linenums="1"
fn main(){
	let x = [1,2,3,4,5]; // Cria uma array com os valores mostrados.
	let mut y = [6,7,8,9,0]; // Cria uma array mutável com os valores mostrados.
	y[0] = 1; // Aqui muda o valor do primeiro dado da array y.
	// x[0] = 6; - Inválido: x não é mutável.
	println!("{} {}",x[0],y[0]); // Printa na tela 1 1\n.
}
```
Código 2:
```rust hl_lines="2-4" linenums="1"
fn main(){
	let x: [i32; 5] = [1,2,3,4,5];
	let y = [0; 5];
	let z: [u32; 5] = [2; 5];
	println!("{:?}",x); // printa [1, 2, 3, 4, 5]\n
	println!("{:?}",y); // printa [0, 0, 0, 0, 0]\n
	println!("{:?}",z); // printa [2, 2, 2, 2, 2]\n
}
```
Código 3:
```rust hl_lines="4" linenums="1"
fn main(){
	let x = [1,2,3,4,5];
	let y = [1,2,3,4,5,6,7,8];
	println!("{} {}",x.len(),y.len()); // Printa 5 8\n.
}
```
Código 4:
```rust hl_lines="3" linenums="1"
fn main(){
	let x = [1,2,3,4,5];
	for num in x{
		println!("{}",num); // Printa cada valor de x, seguido com um \n.
	}
}
```
Código 5:
```rust hl_lines="3" linenums="1"
fn main(){
	let x = [1,2,3,4,5,6];
	println!("{:?}",x); // Printa [1, 2, 3, 4, 5, 6]\n.
}
```
Código 6:
```rust hl_lines="3 6 8 11" linenums="1"
fn main(){
	let x = [1,7,2,1,2,9];
	for num in x{
		println!("{}",num); // Printando cada número para tentar exaurir, que no fim apenas copia os valores.
	}
	println!("{:?}",x); // Continua printando [1, 7, 2, 1, 2, 9]\n
	let y = ["a".to_string(),"b".to_string(),"c".to_string(),"d".to_string(),"e".to_string()];
	for texto in y{
		println!("{}",texto);
	}
	// println!("{:?}",y) - Inválido: possui valores que foram movidos para o for.
}
```
Código 7:
```rust hl_lines="2-5" linenums="1"
fn main(){
	let mut x: [u32; 5];
	// x[0] = 10; - Inválido: valores de x não inicializados.
	x = [0; 5];
	x[0] = 10; // Agora sim funciona sem problemas.
}
```
## Links externos relacionados
- [W3School arrays](https://www.w3schools.com/rust/rust_arrays.php)
## Links
- 👈 **Anterior:** [Tipos de estruturas](../11-Tipos-de-estrutura-de-dados.md)
- ➡️ **Próximo:** [Vectors](Vector.md)