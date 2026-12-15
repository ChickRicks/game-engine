---
status: Em andamento
criado: 2026-11-07
modificado: 2026-11-14
autor: ChickRicks
tipo:
  - aprendizado
---
# Vectors

## Resumo
Guarda múltiplos valores de mesmo tipo, e pode variar seu tamanho. Para montar, usa-se `let foo = vec![bar1,bar2,...];`. Possui métodos iguais a da array, além de `push(valor)` para expandir o vector no final, e `pop()` para remover no final. Também pode usar `insert()` para inserir em um espaço específico, usando `foo.insert(índice,valor);` e `remove()`, na estrutura `foo.remove(índice);`.

## Conteúdo
- Vectors possuem uma estrutura similar às [arrays](Array.md), porém podem mudar de tamanho.
- Para criar um vector, tem que usar a estrutura `let foo = vec![bar1,bar2,...];` ou `let foo = [bar1,bar2,...].to_vec()` (veja código 1).
- Para poder mudar o tamanho de um vector, primeiramente ele precisa ser mutável (veja código 1).
- Para criar um vector com tipo explícito, usa a estrutura `let foo: Vec<T> = vec![...]`, sendo `T` o tipo de variável que o vector aceita (veja código 2).
- Para criar uma estrutura com valores inicializados, usa a estrutura `[foo1;foo2].to_vec()` ou `vec![foo1;foo2]`, sendo `foo1` o valor a preencher, e `foo2` quantos espaços terão o valor (veja código 2).
- Assim como arrays, pode-se usar a função `len()`, chama seus valores usando `foo[n]`, com n saindo de 0 até o tamanho - 1, e printando inteiramente usando `{:?}` (veja código 3).
- Para adicionar valores no fim de um vector, usa o método `push(valor)`, e para remover o valor final, usa o método `pop()`, que retorna o valor removido (veja código 4).
- Para adicionar em um espaço específico, usa o método `insert(índice,valor)`, empurrando os valores para frente, e para remover um valor em um espaço específico, usa o método `remove(índice)`, puxando os valores após o índice para fechar o buraco e retornando o valor removido (veja código 5);
## Descoberta de testes
- Diferente de arrays, o laço `for` em vectors consome todos os tipos de variáveis, incluindo as simples/copy, além das complexas/move (veja código 6).
- Vectors, apesar de parecerem, não são listas encadeadas: funcionam similarmente a vetores que se expandem, tendo um crescimento amortizado para minimizar o custo de aumento. Não possuem o problema de acesso de listas encadeadas, pois é um resultado aritmético, mas possuem custo maior na inserção no meio deles (veja código 7).
- Similar a arrays, para modificar um valor em específico, ele precisa ser inicializado (veja código 8).
## Códigos relacionados
Código 1:
```rust hl_lines="2-4" linenums="1"
fn main(){
	let x = vec![1,2,1,2,3,1,2,3,4]; // Esse vector não pode mudar de tamanho.
	let mut y = vec![4,5,6,4,5,6]; // Esse vector pode mudar de tamanho.
	let z = [9,8,7].to_vec(); // Também funciona para ser vector.
}
```
Código 2:
```rust hl_lines="2-4" linenums="1"
fn main(){
	let x: Vec<i32> = vec![1,2,3,4,5];
	let y = [0; 5].to_vec();
	let z: Vec<u32> = vec![2; 5];
	println!("{:?}",x); // printa [1, 2, 3, 4, 5]\n
	println!("{:?}",y); // printa [0, 0, 0, 0, 0]\n
	println!("{:?}",z); // printa [2, 2, 2, 2, 2]\n
}
```
Código 3:
```rust hl_lines="3 5" linenums="1"
fn main(){
	let x = vec![1,2,1,2,3,1,2,3,4];
	for num in &x{ // A necessidade de &x é que os valores de vectors são movidos em fors, melhor explicado no código 6.
		println!("{}",num); // Printa cada valor de x.
	}
	println!("{} {:?}",x.len(),x); // Printa 9 [1,2,1,2,3,1,2,3,4]\n
}
```
Código 4:
```rust hl_lines="3-5" linenums="1"
fn main(){
	let mut x = vec![1,2,3];
	x.push(2); // Adiciona 2 no fim de x. vector resultante: [1,2,3,2].
	x.push(8); // Adiciona 8 no fim de x. vector resultante: [1,2,3,2,8].
	x.pop(); // Remove o fim de x, sendo o 8. vector resultante: [1,2,3,2].
	println!("{:?}",x); // Printa [1, 2, 3, 2]\n.
}
```
Código 5:
```rust hl_lines="3-4" linenums="1"
fn main(){
	let mut x = vec![1,6,4,2,5];
	x.insert(3, 0); // Adiciona 0 no índice 3 do vector x, depois empurra. vector resultante: [1,6,4,0,2,5].
	x.remove(1); // Remove o valor no índice 1 do vector x, depois puxa os valores. vector resultante: [1,4,0,2,5].
	println!("{:?}",x); // Printa [1, 4, 0, 2, 5].
}
```
Código 6:
```rust hl_lines="3 6 8 11" linenums="1"
fn main(){
	let x = vec![1,7,2,1,2,9];
	for num in x{
		println!("{}",num); // Printando cada número para tentar exaurir, que no fim move os valores do vector.
	}
	//println!("{:?}",x); - Inválido: diferentemente de arrays, aqui foi consumido pelo for.
	let y = vec!["a".to_string(),"b".to_string(),"c".to_string(),"d".to_string(),"e".to_string()];
	for texto in y{
		println!("{}",texto);
	}
	// println!("{:?}",y); - Inválido: possui valores que foram movidos para o for.
}
```
Código 7:
```rust hl_lines="2-11" linenums="1"
fn main(){
	let mut v = Vec::new();
	println!("{} {}", v.len(), v.capacity()); // 0 0
	v.push(1);
	println!("{} {}", v.len(), v.capacity()); // 1 4  - realocou
	v.push(2); v.push(3); v.push(4);
	println!("{} {}", v.len(), v.capacity()); // 4 4  - cheio
	v.push(5);
	println!("{} {}", v.len(), v.capacity()); // 5 8  - dobrou
	v.insert(0, 99); // desloca tudo à direita
	println!("{:?}", v); // [99, 1, 2, 3, 4, 5]
}
```
Código 8:
```rust hl_lines="2-5" linenums="1"
fn main(){
	let mut x: Vec<i32>;
	// x[0] = 10; - Inválido: valores de x não inicializados.
	x = [0;10].to_vec();
	x[0] = 10; // Agora sim funciona sem problemas.
}
```
## Links externos relacionados
- [W3School Vectors](https://www.w3schools.com/rust/rust_vectors.php)

## Links
- 👈 **Anterior:** [Arrays](Array.md)
- ➡️ **Próximo:** [Tuples](Tuple.md)
