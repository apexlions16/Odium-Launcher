use std::collections::BTreeMap;

use crate::DetectionError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum VdfValue {
    String(String),
    Object(VdfObject),
}

pub(crate) type VdfObject = BTreeMap<String, VdfValue>;

pub(crate) fn parse(input: &str) -> Result<VdfObject, DetectionError> {
    let mut parser = Parser::new(input)?;
    let object = parser.parse_object(0)?;
    if parser.peek().is_some() {
        return Err(DetectionError::MalformedManifest);
    }
    Ok(object)
}

pub(crate) fn string<'a>(object: &'a VdfObject, key: &str) -> Option<&'a str> {
    match object.get(key) {
        Some(VdfValue::String(value)) => Some(value),
        _ => None,
    }
}

pub(crate) fn object<'a>(object: &'a VdfObject, key: &str) -> Option<&'a VdfObject> {
    match object.get(key) {
        Some(VdfValue::Object(value)) => Some(value),
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    Text(String),
    Open,
    Close,
}

struct Parser {
    tokens: Vec<Token>,
    offset: usize,
}

impl Parser {
    fn new(input: &str) -> Result<Self, DetectionError> {
        Ok(Self {
            tokens: tokenize(input)?,
            offset: 0,
        })
    }

    fn parse_object(&mut self, depth: usize) -> Result<VdfObject, DetectionError> {
        if depth > 64 {
            return Err(DetectionError::MalformedManifest);
        }
        let mut object = VdfObject::new();
        loop {
            if depth > 0 && matches!(self.peek(), Some(Token::Close)) {
                self.offset += 1;
                return Ok(object);
            }
            let key = match self.next() {
                Some(Token::Text(key)) => key,
                None if depth == 0 => return Ok(object),
                _ => return Err(DetectionError::MalformedManifest),
            };
            let value = match self.next() {
                Some(Token::Text(value)) => VdfValue::String(value),
                Some(Token::Open) => VdfValue::Object(self.parse_object(depth + 1)?),
                _ => return Err(DetectionError::MalformedManifest),
            };
            if object.insert(key, value).is_some() {
                return Err(DetectionError::MalformedManifest);
            }
        }
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.offset)
    }

    fn next(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.offset)?.clone();
        self.offset += 1;
        Some(token)
    }
}

fn tokenize(input: &str) -> Result<Vec<Token>, DetectionError> {
    let mut characters = input.chars().peekable();
    let mut tokens = Vec::new();
    while let Some(character) = characters.next() {
        match character {
            character if character.is_whitespace() => {}
            '/' if characters.peek() == Some(&'/') => {
                characters.next();
                for character in characters.by_ref() {
                    if character == '\n' {
                        break;
                    }
                }
            }
            '{' => tokens.push(Token::Open),
            '}' => tokens.push(Token::Close),
            '"' => tokens.push(Token::Text(parse_quoted(&mut characters)?)),
            _ => {
                let mut value = String::from(character);
                while let Some(next) = characters.peek() {
                    if next.is_whitespace() || matches!(next, '{' | '}') {
                        break;
                    }
                    value.push(characters.next().expect("peeked character"));
                }
                tokens.push(Token::Text(value));
            }
        }
    }
    Ok(tokens)
}

fn parse_quoted<I>(characters: &mut std::iter::Peekable<I>) -> Result<String, DetectionError>
where
    I: Iterator<Item = char>,
{
    let mut value = String::new();
    while let Some(character) = characters.next() {
        match character {
            '"' => return Ok(value),
            '\\' => {
                let escaped = characters.next().ok_or(DetectionError::MalformedManifest)?;
                value.push(match escaped {
                    '\\' => '\\',
                    '"' => '"',
                    'n' => '\n',
                    't' => '\t',
                    other => other,
                });
            }
            other => value.push(other),
        }
    }
    Err(DetectionError::MalformedManifest)
}
