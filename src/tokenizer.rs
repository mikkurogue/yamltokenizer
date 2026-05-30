#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Identifier(String),
    String(String),
    Number(f64),
    Colon,
    Dash,
    NewLine,
    Indent(usize),
    Dedent(usize),
    Eof,
}

pub struct Lexer {
    input: String,
    pos: usize,
    line: usize,
    indent_stack: Vec<usize>,
    at_line_start: bool,
}

impl Lexer {
    pub fn new(input: String) -> Self {
        Self {
            input,
            pos: 0,
            line: 1,
            indent_stack: vec![0],
            at_line_start: true,
        }
    }

    fn remaining(&self) -> &str {
        &self.input[self.pos..]
    }

    fn peek(&self) -> Option<char> {
        self.remaining().chars().next()
    }

    fn peek_next(&self) -> Option<char> {
        let mut chars = self.remaining().chars();
        chars.next().and_then(|_| chars.next())
    }

    fn advance(&mut self) {
        if let Some(ch) = self.peek() {
            self.pos += ch.len_utf8();
            if ch == '\n' {
                self.line += 1;
            }
        }
    }

    fn collect_while(&mut self, pred: impl Fn(char) -> bool) -> String {
        let mut s = String::new();
        while let Some(ch) = self.peek() {
            if pred(ch) {
                s.push(ch);
                self.pos += ch.len_utf8();
            } else {
                break;
            }
        }
        s
    }

    fn skip_line(&mut self) {
        while let Some(ch) = self.peek() {
            if ch == '\n' {
                break;
            }
            self.pos += ch.len_utf8();
        }
    }

    pub fn tokenize(&mut self) -> (Vec<Token>, Vec<String>) {
        let mut tokens = Vec::new();
        let mut errors = Vec::new();

        loop {
            if self.at_line_start {
                let indent = self.collect_while(|c| c == ' ' || c == '\t');
                let indent_len = indent.len();

                if indent.contains('\t') {
                    errors.push(format!(
                        "Line {}: tabs are not allowed for indentation",
                        self.line
                    ));
                }

                match self.peek() {
                    None => {
                        self.emit_dedents(&mut tokens);
                        tokens.push(Token::Eof);
                        break;
                    }
                    Some('\n') => {
                        self.advance();
                        tokens.push(Token::NewLine);
                        continue;
                    }
                    Some('#') => {
                        self.skip_line();
                        if self.peek() == Some('\n') {
                            self.advance();
                        }
                        tokens.push(Token::NewLine);
                        continue;
                    }
                    Some(_) => {
                        let current = *self.indent_stack.last().unwrap();
                        if indent_len > current {
                            self.indent_stack.push(indent_len);
                            tokens.push(Token::Indent(indent_len));
                        } else if indent_len < current {
                            let before = self.indent_stack.clone();
                            while let Some(&top) = self.indent_stack.last() {
                                if top <= indent_len {
                                    break;
                                }
                                self.indent_stack.pop();
                                tokens.push(Token::Dedent(*self.indent_stack.last().unwrap()));
                            }
                            let top = *self.indent_stack.last().unwrap();
                            if top != indent_len {
                                errors.push(format!(
                                    "Line {}: indentation level {} does not match any \
                                     previous level (stack: {:?} → {:?})",
                                    self.line, indent_len, before, self.indent_stack
                                ));
                                self.indent_stack.push(indent_len);
                                tokens.push(Token::Indent(indent_len));
                            }
                        }
                        self.at_line_start = false;
                        continue;
                    }
                }
            }

            match self.peek() {
                None => {
                    self.emit_dedents(&mut tokens);
                    tokens.push(Token::Eof);
                    break;
                }
                Some('\n') => {
                    self.advance();
                    tokens.push(Token::NewLine);
                    self.at_line_start = true;
                }
                Some(' ') | Some('\t') => {
                    self.advance();
                }
                Some(':') => {
                    self.advance();
                    tokens.push(Token::Colon);
                }
                Some('-') => match self.peek_next() {
                    Some(c) if c.is_ascii_digit() => {
                        self.advance();
                        let mut s = String::from("-");
                        s.push_str(&self.collect_while(|c| c.is_ascii_digit() || c == '.'));
                        tokens.push(Token::Number(s.parse().unwrap_or(0.0)));
                    }
                    Some(' ') | Some('\n') | None => {
                        self.advance();
                        tokens.push(Token::Dash);
                    }
                    _ => {
                        let s = self.collect_while(|c| !c.is_whitespace() && c != ':' && c != '#');
                        tokens.push(Token::Identifier(s));
                    }
                },
                Some('\'') => {
                    self.advance();
                    let s = self.collect_while(|c| c != '\'');
                    self.advance();
                    tokens.push(Token::String(s));
                }
                Some('"') => {
                    self.advance();
                    let s = self.collect_while(|c| c != '"');
                    self.advance();
                    tokens.push(Token::String(s));
                }
                Some('#') => {
                    self.skip_line();
                    if self.peek() == Some('\n') {
                        self.advance();
                    }
                    tokens.push(Token::NewLine);
                    self.at_line_start = true;
                }
                Some(c) if c.is_ascii_digit() => {
                    let s = self.collect_while(|c| c.is_ascii_digit() || c == '.');
                    if let Ok(n) = s.parse::<f64>() {
                        tokens.push(Token::Number(n));
                    } else {
                        tokens.push(Token::Identifier(s));
                    }
                }
                Some('.') => {
                    let s = self.collect_while(|c| c.is_ascii_digit() || c == '.');
                    if s == "." {
                        tokens.push(Token::Identifier(s));
                    } else if let Ok(n) = s.parse::<f64>() {
                        tokens.push(Token::Number(n));
                    } else {
                        tokens.push(Token::Identifier(s));
                    }
                }
                Some('+') => {
                    let s = self.collect_while(|c| c.is_ascii_digit() || c == '.');
                    if s == "+" {
                        tokens.push(Token::Identifier(s));
                    } else if let Ok(n) = s.parse::<f64>() {
                        tokens.push(Token::Number(n));
                    } else {
                        tokens.push(Token::Identifier(s));
                    }
                }
                Some(_) => {
                    let ident = self.collect_while(|c| !c.is_whitespace() && c != ':' && c != '#');
                    tokens.push(Token::Identifier(ident));
                }
            }
        }

        (tokens, errors)
    }

    fn emit_dedents(&mut self, tokens: &mut Vec<Token>) {
        while self.indent_stack.len() > 1 {
            self.indent_stack.pop();
            tokens.push(Token::Dedent(*self.indent_stack.last().unwrap()));
        }
    }
}
