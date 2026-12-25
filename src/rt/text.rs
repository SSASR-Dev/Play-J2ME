//! java.lang.String (UTF-16) and StringBuffer.

use super::*;

pub type JStr = Ref<Vec<u16>>;

pub fn jstr(s: &str) -> JStr {
    Ref::from(s.encode_utf16().collect::<Vec<u16>>())
}

/// Anything that can be appended to a string.
pub trait Text {
    fn write(&self, out: &mut Vec<u16>);
}
macro_rules! display_text { ($($t:ty)*) => { $(impl Text for $t {
    fn write(&self, out: &mut Vec<u16>) { out.extend(self.to_string().encode_utf16()) }
})* } }
display_text!(i8 i16 i32 i64 bool);
impl Text for JStr {
    fn write(&self, out: &mut Vec<u16>) {
        if self.is_null() {
            out.extend("null".encode_utf16())
        } else {
            out.extend_from_slice(self)
        }
    }
}
pub struct Chr(pub u16);
impl Text for Chr {
    fn write(&self, out: &mut Vec<u16>) {
        out.push(self.0)
    }
}

fn slice(v: &[u16], a: i32, b: i32) -> JStr {
    if a < 0 || b < a || b as usize > v.len() {
        panic!("StringIndexOutOfBoundsException");
    }
    Ref::from(v[a as usize..b as usize].to_vec())
}

impl JStr {
    pub fn concat(parts: &[&dyn Text]) -> Self {
        let mut v = Vec::new();
        parts.iter().for_each(|p| p.write(&mut v));
        Ref::from(v)
    }
    /// new String(bytes, encoding)
    pub fn new_2(b: Arr<i8>, enc: JStr) -> Self {
        let n = b.len();
        Self::new_4(b, 0, n, enc)
    }
    /// new String(chars, offset, count)
    pub fn new_3(c: Arr<u16>, from: i32, n: i32) -> Self {
        slice(&c.to_vec(), from, from + n)
    }
    /// new String(bytes, offset, count, encoding)
    pub fn new_4(b: Arr<i8>, from: i32, n: i32, enc: JStr) -> Self {
        let raw: Vec<u8> = b.to_vec()[from as usize..(from + n) as usize].iter().map(|&v| v as u8).collect();
        if enc.equals(jstr("UTF-8")) {
            jstr(&String::from_utf8_lossy(&raw))
        } else {
            Ref::from(raw.iter().map(|&v| v as u16).collect::<Vec<u16>>())
        }
    }
    pub fn length(&self) -> i32 {
        self.as_slice().len() as i32
    }
    pub fn char_at(&self, i: i32) -> u16 {
        match self.as_slice().get(i as usize) {
            Some(&c) => c,
            None => panic!("StringIndexOutOfBoundsException"),
        }
    }
    pub fn equals(&self, o: JStr) -> bool {
        !o.is_null() && self.as_slice() == o.as_slice()
    }
    pub fn compare_to(&self, o: JStr) -> i32 {
        let (a, b) = (self.as_slice(), o.as_slice());
        for (x, y) in a.iter().zip(b) {
            if x != y {
                return *x as i32 - *y as i32;
            }
        }
        a.len() as i32 - b.len() as i32
    }
    pub fn index_of_1(&self, c: i32) -> i32 {
        self.index_of_2(c, 0)
    }
    pub fn index_of_2(&self, c: i32, from: i32) -> i32 {
        let from = from.max(0) as usize;
        self.iter().skip(from).position(|&v| v as i32 == c).map_or(-1, |p| (p + from) as i32)
    }
    pub fn substring_1(&self, a: i32) -> JStr {
        slice(self, a, self.length())
    }
    pub fn substring_2(&self, a: i32, b: i32) -> JStr {
        slice(self, a, b)
    }
    pub fn trim(&self) -> JStr {
        let v = self.as_slice();
        let a = v.iter().position(|&c| c > 32).unwrap_or(v.len());
        let b = v.iter().rposition(|&c| c > 32).map_or(a, |p| p + 1);
        slice(v, a as i32, b as i32)
    }
    pub fn to_char_array(&self) -> Arr<u16> {
        Arr::of(self.as_slice().to_vec())
    }
    pub fn to_rust(&self) -> String {
        String::from_utf16_lossy(self)
    }
}

pub fn string_value_of_1(v: impl Text) -> JStr {
    JStr::concat(&[&v])
}

#[derive(Default)]
pub struct Buffer(std::cell::RefCell<Vec<u16>>);
pub type StringBuffer = Ref<Buffer>;
impl StringBuffer {
    pub fn new_0() -> Self {
        Ref::from(Buffer::default())
    }
    fn buf(&self) -> std::cell::RefMut<'_, Vec<u16>> {
        (**self).0.borrow_mut()
    }
    pub fn append(&self, t: &dyn Text) -> Self {
        t.write(&mut self.buf());
        self.clone()
    }
    pub fn append_char(&self, c: u16) -> Self {
        self.buf().push(c);
        self.clone()
    }
    pub fn delete(&self, a: i32, b: i32) -> Self {
        let n = self.length();
        self.buf().drain(a as usize..b.min(n) as usize);
        self.clone()
    }
    pub fn length(&self) -> i32 {
        self.buf().len() as i32
    }
    pub fn get_chars(&self, a: i32, b: i32, out: Arr<u16>, at: i32) {
        for i in a..b {
            out.put(at + i - a, self.buf()[i as usize]);
        }
    }
    pub fn to_string(&self) -> JStr {
        Ref::from(self.buf().clone())
    }
}
