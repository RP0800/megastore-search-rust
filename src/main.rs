use megastore_search::{SearchIndex, populate_index};

fn main() {
    println!("Iniciando o Sistema de Busca Otimizado da MegaStore...");

    // 1. Cria e popula o índice de busca
    let mut index = SearchIndex::new();
    populate_index(&mut index);
    println!("Catálogo indexado com sucesso.");

    // 2. Demonstração de Busca 1: Busca por palavra-chave simples
    let query1 = "smartphone";
    println!("\n--- Busca por: '{}' ---", query1);
    let results1 = index.search(query1, None);
    if results1.is_empty() {
        println!("Nenhum resultado encontrado.");
    } else {
        println!("Resultados encontrados ({}):", results1.len());
        for product in results1 {
            println!("  - SKU: {}, Nome: {}, Categoria: {}", product.sku, product.name, product.category);
        }
    }

    // 3. Demonstração de Busca 2: Busca por múltiplas palavras-chave (interseção)
    let query2 = "calça slim";
    println!("\n--- Busca por: '{}' ---", query2);
    let results2 = index.search(query2, None);
    if results2.is_empty() {
        println!("Nenhum resultado encontrado.");
    } else {
        println!("Resultados encontrados ({}):", results2.len());
        for product in results2 {
            println!("  - SKU: {}, Nome: {}, Categoria: {}", product.sku, product.name, product.category);
        }
    }

    // 4. Demonstração de Busca 3: Busca com filtro de categoria
    let query3 = "carregador";
    let filter3 = Some("Eletrônicos");
    println!("\n--- Busca por: '{}' na Categoria: '{}' ---", query3, filter3.unwrap());
    let results3 = index.search(query3, filter3);
    if results3.is_empty() {
        println!("Nenhum resultado encontrado.");
    } else {
        println!("Resultados encontrados ({}):", results3.len());
        for product in results3 {
            println!("  - SKU: {}, Nome: {}, Categoria: {}", product.sku, product.name, product.category);
        }
    }

    // 5. Demonstração de Busca 4: Busca sem resultados
    let query4 = "geladeira";
    println!("\n--- Busca por: '{}' ---", query4);
    let results4 = index.search(query4, None);
    if results4.is_empty() {
        println!("Nenhum resultado encontrado.");
    } else {
        println!("Resultados encontrados ({}):", results4.len());
    }
}

