//! Minimal zero-dependency recursive JSON parser for Minecraft Bedrock
//! `.geo.json` and `.animation.json` files.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum JsonVal {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<JsonVal>),
    Obj(BTreeMap<String, JsonVal>),
}

impl JsonVal {
    pub fn parse(src: &str) -> Option<Self> {
        let mut p = Parser { s: src.as_bytes(), i: 0 };
        p.skip_ws();
        p.parse_value()
    }

    pub fn as_obj(&self) -> Option<&BTreeMap<String, JsonVal>> {
        match self {
            JsonVal::Obj(m) => Some(m),
            _ => None,
        }
    }

    pub fn as_arr(&self) -> Option<&[JsonVal]> {
        match self {
            JsonVal::Arr(v) => Some(v),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            JsonVal::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            JsonVal::Num(n) => Some(*n),
            _ => None,
        }
    }

    pub fn as_f32(&self) -> Option<f32> {
        self.as_f64().map(|v| v as f32)
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            JsonVal::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn get(&self, key: &str) -> Option<&JsonVal> {
        self.as_obj()?.get(key)
    }

    pub fn as_vec3(&self) -> Option<[f32; 3]> {
        let a = self.as_arr()?;
        if a.len() < 3 {
            return None;
        }
        Some([a[0].as_f32()?, a[1].as_f32()?, a[2].as_f32()?])
    }

    pub fn as_vec2(&self) -> Option<[f32; 2]> {
        let a = self.as_arr()?;
        if a.len() < 2 {
            return None;
        }
        Some([a[0].as_f32()?, a[1].as_f32()?])
    }
}

struct Parser<'a> {
    s: &'a [u8],
    i: usize,
}

impl<'a> Parser<'a> {
    fn skip_ws(&mut self) {
        while self.i < self.s.len() {
            match self.s[self.i] {
                b' ' | b'\t' | b'\r' | b'\n' => self.i += 1,
                b'/' if self.i + 1 < self.s.len() && self.s[self.i + 1] == b'/' => {
                    while self.i < self.s.len() && self.s[self.i] != b'\n' {
                        self.i += 1;
                    }
                }
                _ => break,
            }
        }
    }

    fn peek(&self) -> Option<u8> {
        self.s.get(self.i).copied()
    }

    fn parse_value(&mut self) -> Option<JsonVal> {
        self.skip_ws();
        match self.peek()? {
            b'{' => self.parse_obj(),
            b'[' => self.parse_arr(),
            b'"' => self.parse_str().map(JsonVal::Str),
            b't' => {
                if self.s[self.i..].starts_with(b"true") {
                    self.i += 4;
                    Some(JsonVal::Bool(true))
                } else {
                    None
                }
            }
            b'f' => {
                if self.s[self.i..].starts_with(b"false") {
                    self.i += 5;
                    Some(JsonVal::Bool(false))
                } else {
                    None
                }
            }
            b'n' => {
                if self.s[self.i..].starts_with(b"null") {
                    self.i += 4;
                    Some(JsonVal::Null)
                } else {
                    None
                }
            }
            b'-' | b'0'..=b'9' => self.parse_num().map(JsonVal::Num),
            _ => None,
        }
    }

    fn parse_str(&mut self) -> Option<String> {
        if self.peek()? != b'"' {
            return None;
        }
        self.i += 1;
        let mut out = String::new();
        while self.i < self.s.len() {
            let b = self.s[self.i];
            if b == b'"' {
                self.i += 1;
                return Some(out);
            } else if b == b'\\' {
                self.i += 1;
                let esc = *self.s.get(self.i)?;
                self.i += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    other => out.push(other as char),
                }
            } else {
                let tail = std::str::from_utf8(&self.s[self.i..]).ok()?;
                let ch = tail.chars().next()?;
                out.push(ch);
                self.i += ch.len_utf8();
            }
        }
        None
    }

    fn parse_num(&mut self) -> Option<f64> {
        let start = self.i;
        if self.peek() == Some(b'-') {
            self.i += 1;
        }
        while let Some(b) = self.peek() {
            if b.is_ascii_digit() || matches!(b, b'.' | b'e' | b'E' | b'+' | b'-') {
                self.i += 1;
            } else {
                break;
            }
        }
        std::str::from_utf8(&self.s[start..self.i]).ok()?.parse::<f64>().ok()
    }

    fn parse_arr(&mut self) -> Option<JsonVal> {
        self.i += 1; // '['
        let mut arr = Vec::new();
        loop {
            self.skip_ws();
            if self.peek() == Some(b']') {
                self.i += 1;
                return Some(JsonVal::Arr(arr));
            }
            arr.push(self.parse_value()?);
            self.skip_ws();
            if self.peek() == Some(b',') {
                self.i += 1;
            } else if self.peek() == Some(b']') {
                self.i += 1;
                return Some(JsonVal::Arr(arr));
            } else {
                return None;
            }
        }
    }

    fn parse_obj(&mut self) -> Option<JsonVal> {
        self.i += 1; // '{'
        let mut map = BTreeMap::new();
        loop {
            self.skip_ws();
            if self.peek() == Some(b'}') {
                self.i += 1;
                return Some(JsonVal::Obj(map));
            }
            let key = self.parse_str()?;
            self.skip_ws();
            if self.peek() != Some(b':') {
                return None;
            }
            self.i += 1;
            let val = self.parse_value()?;
            map.insert(key, val);
            self.skip_ws();
            if self.peek() == Some(b',') {
                self.i += 1;
            } else if self.peek() == Some(b'}') {
                self.i += 1;
                return Some(JsonVal::Obj(map));
            } else {
                return None;
            }
        }
    }
}
