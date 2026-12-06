---
status: Em andamento
criado: 2026-12-01
modificado: 2026-12-01
autor: ChickRicks
---

# Trilha
Plano de execução do motor. Ordem das camadas, marcos e o que vem depois.

# Início: Estudos
Fase de início, para estudar os fundamentos dos por trás do funcionamento inicial.

- Fundamentos de rust: o plano da engine é ser montada em rust, por nenhum motivo necessariamente de eficiência, velocidade ou qualquer comparação com c++. A escolha foi porque eu quis aprender rust por curiosidade, agora tenho um motivo para aprender rust.
- Matemática gráfica: para poder ter capacidade de montar os sistemas de física, terá um estudo realista do funcionamento matemático importante por trás da engine. Está documentado para consulta minha caso necessário, diminuindo as consultas futuras em livros de estudo.
- Fundamentos de computação gráfica: um entendimento de como se mexe na saída de vídeo de computadores ainda é necessário para poder fazer os jogos funcionarem corretamente, incluindo para a GUI futura da engine.
- GPU com WGPU: o estudo da ferramenta que será usada para a produção da engine.

# Engine: o básico
Início da montagem da engine, desde a montagem do projeto até a montagem real da engine.

- Arquitetura: a estrutura inicial da engine, com os planos do que será incluso nela de início.
- Subsistemas: subsistemas de entrada (mouse,teclado,controles de vários tipos), saída (auto-falantes, monitor, etc) e física interna da engine.
- GUI da engine: após os subsistemas concluídos, começar a amostrar o que acontece por trás do funcionamento real da engine e traduzir em algo melhor para os olhos

# Planos futuros
Conteúdos não planejados para o lançamento inicial, mas que ainda me são curiosos sobre a montagem. Não está em ordem de montagem, apenas na montagem de idealização.

- Linguagem própria: depois da engine estar completa, também terá uma montagem de um interpretador da língua montada em rust. Não está nos planos iniciais pois há preferência para o funcionamento geral primeiro
- Compatibilidade com ARM: há uma curiosidade pessoal de montagem de sistemas x86 em comparação com ARM. O plano seria montar a engine primeiramente ser capaz de ser usada tanto em x86 quanto em ARM, e depois os jogos podem ser lançados em ambas plataformas (usando um botão pré-pronto).

# Devlogs e Tags
Detalhes do site, sobre o que não encaixa diretamente nas páginas montadas.

- Com grandes atualizações futuras da engine(isso sendo escrito quando structs foram estudadas), terá notas de atualizações importantes dos subsistemas atualizados da engine, detalhando o que teve de novo, o que foi mudado, com o motivo da troca, e correções de bugs.
- Tags terão maior importância na montagem da engine (qual subsistema seria, por exemplo).