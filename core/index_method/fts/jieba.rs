//! Chinese tokenizer for FTS indexes, built on `jieba-rs`.

use crate::sync::LazyLock;
use jieba_rs::{Jieba, Token as JiebaToken, TokenizeMode};
use tantivy::tokenizer::{TextAnalyzer, Token, TokenStream, Tokenizer};

/// The dictionary is large, so load it once for every index and query.
static JIEBA: LazyLock<Jieba> = LazyLock::new(Jieba::new);

/// Build the analyzer that FTS registers under the name `jieba`.
pub(super) fn analyzer() -> TextAnalyzer {
    TextAnalyzer::builder(JiebaTokenizer)
        .filter(tantivy::tokenizer::LowerCaser)
        .build()
}

/// Splits Chinese text into words with jieba-rs.
#[derive(Clone)]
struct JiebaTokenizer;

impl Tokenizer for JiebaTokenizer {
    type TokenStream<'a> = JiebaTokenStream<'a>;

    fn token_stream<'a>(&mut self, text: &'a str) -> Self::TokenStream<'a> {
        JiebaTokenStream::new(text)
    }
}

/// Streams the words that jieba finds in one text.
struct JiebaTokenStream<'a> {
    tokens: std::vec::IntoIter<JiebaToken<'a>>,
    token: Token,
}

impl<'a> JiebaTokenStream<'a> {
    fn new(text: &'a str) -> Self {
        // Search mode also emits the dictionary words inside a longer word, so
        // a query for a word matches the document that contains only the
        // longer word. Whitespace and punctuation alone are not terms.
        let tokens = JIEBA
            .tokenize(text, TokenizeMode::Search, true)
            .into_iter()
            .filter(|token| token.word.chars().any(|c| c.is_alphanumeric()))
            .collect::<Vec<_>>();
        Self {
            tokens: tokens.into_iter(),
            token: Token::default(),
        }
    }
}

impl TokenStream for JiebaTokenStream<'_> {
    fn advance(&mut self) -> bool {
        let Some(jieba_token) = self.tokens.next() else {
            return false;
        };
        self.token.offset_from = jieba_token.byte_start;
        self.token.offset_to = jieba_token.byte_end;
        self.token.position = jieba_token.start;
        self.token.position_length = jieba_token.end - jieba_token.start;
        self.token.text.clear();
        self.token.text.push_str(jieba_token.word);
        true
    }

    fn token(&self) -> &Token {
        &self.token
    }

    fn token_mut(&mut self) -> &mut Token {
        &mut self.token
    }
}
