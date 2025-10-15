# Sistema de Busca Otimizado para Catálogo de Produtos - MegaStore

## Descrição do Projeto

Este projeto apresenta uma solução otimizada para o sistema de busca do catálogo de produtos da "MegaStore", conforme o desafio proposto. O objetivo principal é garantir que os clientes encontrem os produtos desejados de forma rápida e eficiente, mesmo em um catálogo com milhões de itens.

A solução implementada utiliza **Tabelas Hash (`std::collections::HashMap` em Rust)** para indexação de dados, permitindo buscas de complexidade de tempo média $O(1)$ para recuperação de produtos por SKU e buscas otimizadas por palavra-chave e categoria através de índices invertidos.

## Tecnologias Utilizadas

*   **Linguagem de Programação:** Rust (Edição 2024)
*   **Gerenciador de Pacotes:** Cargo
*   **Estruturas de Dados Principais:** `std::collections::HashMap` (Tabela Hash)
*   **Ferramentas de Teste:** `cargo test` (Testes unitários integrados)

## Instruções de Como Executar o Sistema de Busca

Para compilar e executar o sistema de busca, siga os passos abaixo. Certifique-se de ter o **Rust Toolchain** instalado (via `rustup`).

1.  **Navegue até o diretório do projeto:**
    ```bash
    cd megastore_search
    ```

2.  **Compile e execute o projeto:**
    O comando `cargo run` compila o código e executa o arquivo `src/main.rs`, que contém uma demonstração do sistema de busca com dados de exemplo.
    ```bash
    cargo run
    ```

    **Saída Esperada (Exemplo):**
    ```
    Iniciando o Sistema de Busca Otimizado da MegaStore...
    Catálogo indexado com sucesso.
    
    --- Busca por: 'smartphone' ---
    Resultados encontrados (1):
      - SKU: ELEC001, Nome: Smartphone X Pro, Categoria: Eletrônicos
    
    --- Busca por: 'calça slim' ---
    Resultados encontrados (1):
      - SKU: MODA011, Nome: Calça Jeans Slim Fit, Categoria: Vestuário
    
    --- Busca por: 'carregador' na Categoria: 'Eletrônicos' ---
    Resultados encontrados (1):
      - SKU: ELEC003, Nome: Carregador Portátil USB-C, Categoria: Eletrônicos
    
    --- Busca por: 'geladeira' ---
    Nenhum resultado encontrado.
    ```

## Instruções de Como Executar os Testes

Os testes unitários garantem a funcionalidade e a precisão dos algoritmos de indexação e busca.

1.  **Navegue até o diretório do projeto:**
    ```bash
    cd megastore_search
    ```

2.  **Execute os testes:**
    ```bash
    cargo test
    ```

    **Saída Esperada (Exemplo):**
    ```
    running 7 tests
    test tests::test_category_indexing ... ok
    test tests::test_add_product_and_catalog_lookup ... ok
    test tests::test_keyword_indexing ... ok
    test tests::test_multi_word_search ... ok
    test tests::test_simple_search ... ok
    test tests::test_search_with_category_filter ... ok
    test tests::test_no_results ... ok
    test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
    ```

## Arquitetura do Sistema

O sistema é modularizado em Rust, com a lógica de indexação e busca encapsulada na biblioteca (`src/lib.rs`) e a demonstração de uso no binário principal (`src/main.rs`).

| Módulo | Descrição |
| :--- | :--- |
| `Product` (Struct) | Representa um item do catálogo com atributos como `sku`, `name`, `brand`, `category` e `price`. |
| `SearchIndex` (Struct) | Estrutura central que gerencia os índices. Contém o catálogo principal e os índices auxiliares baseados em `HashMap`. |
| `add_product` (Método) | Função de indexação que insere o produto no catálogo principal e atualiza os índices invertidos. |
| `search` (Método) | Função principal de busca que utiliza os índices invertidos para encontrar SKUs relevantes e recupera os objetos `Product` do catálogo principal. |

## Algoritmos e Estruturas de Dados Utilizados

O projeto foca na utilização estratégica de **Tabelas Hash** para otimizar o desempenho da busca.

### Catálogo Principal (Tabela Hash)

*   **Estrutura:** `HashMap<String, Product>`
*   **Chave:** `sku` (Identificador único do produto).
*   **Função:** Permite a recuperação instantânea (complexidade $O(1)$ em média) do objeto `Product` completo a partir do seu SKU.

### Índices Invertidos (Tabelas Hash Auxiliares)

Para buscas por atributos (palavra-chave, categoria), utilizamos o conceito de **Índice Invertido**, onde a chave é o termo de busca e o valor é uma lista de SKUs que contêm esse termo.

*   **Índice por Palavra-chave:** `HashMap<String, Vec<String>>`
    *   **Função:** Mapeia palavras-chave (tokens do nome do produto) para os SKUs correspondentes. A busca por múltiplas palavras-chave é realizada através da **interseção** das listas de SKUs.
*   **Índice por Categoria:** `HashMap<String, Vec<String>>`
    *   **Função:** Mapeia o nome da categoria para os SKUs pertencentes a ela, permitindo a filtragem rápida.

## Considerações sobre Desempenho e Escalabilidade

A escolha da Tabela Hash como estrutura de dados fundamental é a chave para a **escalabilidade** e o **desempenho** do sistema.

*   **Desempenho (Tempo de Resposta):**
    *   A complexidade de tempo média para as operações de indexação e busca é próxima de $O(1)$ (tempo constante), o que significa que o tempo de resposta não aumenta linearmente com o tamanho do catálogo.
    *   A busca por palavra-chave envolve a recuperação de listas de SKUs e a operação de interseção, que é mais rápida do que a busca linear em um catálogo não indexado.
*   **Escalabilidade (Volume de Dados):**
    *   O sistema é altamente escalável, pois o desempenho da busca é mantido mesmo com o crescimento do catálogo para milhões de produtos. O principal requisito de recurso será a **memória RAM** para armazenar o catálogo principal e os índices invertidos.

## Licença

Este projeto está licenciado sob a licença MIT.

