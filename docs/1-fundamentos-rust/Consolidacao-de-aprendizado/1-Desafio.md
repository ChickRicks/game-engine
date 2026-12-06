# Desafio

Para consolidar o conhecimento de rust, montarei um programa que monta os por trás de uma árvore binária de busca rubro negra esquerdista (ABBRNE/LLRBBST).

# Por quê?

Dado que envolve conceitos de basicamente tudo de uma linguagem, e também é algo de conhecimento prévio meu, foi uma boa escolha. Não acredito que fazer isso cubra 100% da língua, mas é bom pra entender corretamente o que vai entrar.

# Verificação

O código será testado adicionando/removendo dados da árvore aleatórios, incluindo valores que não existem (no caso de remoção). Um teste possível seria: insere(2), busca(2), insere(10), insere (32), busca(1), remove(2), remove(1). Em teoria (sem montar a árvore corretamente, apenas execuntando em ordem) seria colocar 2, busca 2 corretamente, insere 10, insere 32, busca falha para 1, remover 2, remoção falha de 1.