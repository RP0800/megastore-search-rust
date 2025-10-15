use std::collections::HashMap;

/// Estrutura que representa um produto no catálogo da MegaStore.
#[derive(Debug, Clone, PartialEq)]
pub struct Product {
    pub sku: String,
    pub name: String,
    pub brand: String,
    pub category: String,
    pub price: f64,
    // Outros campos relevantes podem ser adicionados aqui
}

/// Estrutura principal para o índice de busca otimizado.
pub struct SearchIndex {
    // Catálogo principal: Mapeia SKU para o objeto Product completo (Busca O(1) por SKU)
    catalog: HashMap<String, Product>,
    // Índice invertido por palavra-chave (Tokenização do nome/descrição)
    // Mapeia palavra-chave para uma lista de SKUs
    keyword_index: HashMap<String, Vec<String>>,
    // Índice por categoria
    // Mapeia categoria para uma lista de SKUs
    category_index: HashMap<String, Vec<String>>,
}

impl SearchIndex {
    /// Cria uma nova instância de SearchIndex.
    pub fn new() -> Self {
        SearchIndex {
            catalog: HashMap::new(),
            keyword_index: HashMap::new(),
            category_index: HashMap::new(),
        }
    }

    /// Adiciona um produto ao catálogo e o indexa.
    pub fn add_product(&mut self, product: Product) {
        let sku = product.sku.clone();
        
        // 1. Adiciona ao catálogo principal
        self.catalog.insert(sku.clone(), product.clone());

        // 2. Indexa por palavra-chave (tokenização simples do nome)
        for keyword in product.name.to_lowercase().split_whitespace() {
            self.keyword_index
                .entry(keyword.to_string())
                .or_insert_with(Vec::new)
                .push(sku.clone());
        }

        // 3. Indexa por categoria
        self.category_index
            .entry(product.category.to_lowercase())
            .or_insert_with(Vec::new)
            .push(sku.clone());
    }

    /// Realiza uma busca no catálogo.
    /// Retorna um vetor de referências aos produtos encontrados.
    pub fn search(&self, query: &str, category_filter: Option<&str>) -> Vec<&Product> {
        let query_lower = query.to_lowercase();
        let mut result_skus: Vec<String> = Vec::new();

        // 1. Busca por palavra-chave (interseção simples de tokens)
        let tokens: Vec<&str> = query_lower.split_whitespace().collect();
        
        if tokens.is_empty() {
            return Vec::new();
        }

        // Começa com a lista de SKUs do primeiro token
        if let Some(skus) = self.keyword_index.get(tokens[0]) {
            result_skus.extend(skus.iter().cloned());
        } else {
            return Vec::new(); // Se o primeiro token não for encontrado, não há resultados
        }

        // Interseção com os SKUs dos tokens subsequentes
        for token in tokens.iter().skip(1) {
            if let Some(next_skus) = self.keyword_index.get(*token) {
                result_skus.retain(|sku| next_skus.contains(sku));
            } else {
                // Se um token não for encontrado, a interseção é vazia
                return Vec::new();
            }
        }

        // 2. Filtragem por Categoria
        if let Some(category) = category_filter {
            let category_lower = category.to_lowercase();
            if let Some(category_skus) = self.category_index.get(&category_lower) {
                result_skus.retain(|sku| category_skus.contains(sku));
            } else {
                // Se a categoria não existir, o resultado é vazio
                return Vec::new();
            }
        }

        // 3. Recuperação final dos objetos Product
        result_skus.iter()
            .filter_map(|sku| self.catalog.get(sku))
            .collect()
    }
}

// Função auxiliar para popular o índice com dados de exemplo
pub fn populate_index(index: &mut SearchIndex) {
    let products = vec![
        Product {
            sku: "ELEC001".to_string(),
            name: "Smartphone X Pro".to_string(),
            brand: "TechCorp".to_string(),
            category: "Eletrônicos".to_string(),
            price: 4999.99,
        },
        Product {
            sku: "ELEC002".to_string(),
            name: "Fone de Ouvido Bluetooth".to_string(),
            brand: "AudioMax".to_string(),
            category: "Eletrônicos".to_string(),
            price: 299.50,
        },
        Product {
            sku: "MODA010".to_string(),
            name: "Camiseta Algodão Básica".to_string(),
            brand: "ComfortWear".to_string(),
            category: "Vestuário".to_string(),
            price: 59.90,
        },
        Product {
            sku: "MODA011".to_string(),
            name: "Calça Jeans Slim Fit".to_string(),
            brand: "DenimStyle".to_string(),
            category: "Vestuário".to_string(),
            price: 189.90,
        },
        Product {
            sku: "ELEC003".to_string(),
            name: "Carregador Portátil USB-C".to_string(),
            brand: "TechCorp".to_string(),
            category: "Eletrônicos".to_string(),
            price: 120.00,
        },
    ];

    for product in products {
        index.add_product(product);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_product_and_catalog_lookup() {
        let mut index = SearchIndex::new();
        let product = Product {
            sku: "TEST001".to_string(),
            name: "Produto Teste".to_string(),
            brand: "Marca Teste".to_string(),
            category: "Categoria Teste".to_string(),
            price: 10.00,
        };
        index.add_product(product.clone());

        // Verifica se o produto está no catálogo principal
        assert!(index.catalog.contains_key("TEST001"));
        assert_eq!(index.catalog.get("TEST001").unwrap().name, "Produto Teste");
    }

    #[test]
    fn test_keyword_indexing() {
        let mut index = SearchIndex::new();
        let product = Product {
            sku: "TEST002".to_string(),
            name: "Produto Azul Grande".to_string(),
            brand: "Marca Teste".to_string(),
            category: "Categoria Teste".to_string(),
            price: 20.00,
        };
        index.add_product(product);

        // Verifica se as palavras-chave foram indexadas
        assert!(index.keyword_index.contains_key("produto"));
        assert!(index.keyword_index.contains_key("azul"));
        assert!(index.keyword_index.contains_key("grande"));
        assert_eq!(index.keyword_index.get("azul").unwrap().len(), 1);
    }

    #[test]
    fn test_category_indexing() {
        let mut index = SearchIndex::new();
        let product = Product {
            sku: "TEST003".to_string(),
            name: "Produto Categoria".to_string(),
            brand: "Marca Teste".to_string(),
            category: "Livros".to_string(),
            price: 30.00,
        };
        index.add_product(product);

        // Verifica se a categoria foi indexada
        assert!(index.category_index.contains_key("livros"));
        assert_eq!(index.category_index.get("livros").unwrap().len(), 1);
    }

    #[test]
    fn test_simple_search() {
        let mut index = SearchIndex::new();
        populate_index(&mut index);

        // Busca por uma palavra-chave
        let results = index.search("smartphone", None);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].sku, "ELEC001");
    }

    #[test]
    fn test_multi_word_search() {
        let mut index = SearchIndex::new();
        populate_index(&mut index);

        // Busca por múltiplas palavras-chave (interseção)
        let results = index.search("smartphone pro", None);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].sku, "ELEC001");
    }

    #[test]
    fn test_search_with_category_filter() {
        let mut index = SearchIndex::new();
        populate_index(&mut index);

        // Busca por palavra-chave e filtro de categoria
        let results = index.search("fone", Some("Eletrônicos"));
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].sku, "ELEC002");

        // Busca que não deve retornar resultados (fone em vestuário)
        let results_fail = index.search("fone", Some("Vestuário"));
        assert_eq!(results_fail.len(), 0);
    }

    #[test]
    fn test_no_results() {
        let mut index = SearchIndex::new();
        populate_index(&mut index);

        // Busca por palavra-chave inexistente
        let results = index.search("inexistente", None);
        assert_eq!(results.len(), 0);
    }
}
