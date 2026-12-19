use std::{
  fmt::{Display, Formatter},
  str::FromStr,
};

use crate::{
  common::{
    DynValueKwr, FreeFormat,
    read::KwrFormatRead,
    write::{FreeFormatWrite, KwrFormatWrite},
  },
  error::{Error, new_0_or_1_repeatcount, new_unexpected_value, new_unexpected_value_list},
};

/// Repeat count and extra character.
#[derive(Debug)]
pub struct RepeatCountAndExtraChar {
  /// Repeat count
  r: Option<u32>,
  /// Extra char (?)
  a: Option<u8>,
}
impl RepeatCountAndExtraChar {
  fn new(r: Option<u32>, a: Option<u8>) -> Self {
    Self { r, a }
  }
  pub fn with_r(self, r: u16) -> Self {
    self.with_repeat_count(u32::from(r))
  }
  pub fn with_repeat_count(mut self, count: u32) -> Self {
    self.r = Some(count);
    self
  }
  pub fn with_a(mut self, a: u8) -> Self {
    self.a = Some(a);
    self
  }
  fn to_string_with(&self, letter: u8) -> String {
    match (self.r, self.a) {
      (None, None) => format!("{}", letter as char),
      (Some(r), None) => format!("{}{}", r, letter as char),
      (None, Some(a)) => format!("{}{}", letter as char, a as char),
      (Some(r), Some(a)) => format!("{}{}{}", r, letter as char, a as char),
    }
  }
  pub fn repeat_count(&self) -> u32 {
    self.r.unwrap_or(1)
  }
}
impl Default for RepeatCountAndExtraChar {
  fn default() -> Self {
    Self::new(None, None)
  }
}
/*
impl From<ZeroOrOneRepeatCountAndExtraChar> for RepeatCountAndExtraChar {
  fn from(value: ZeroOrOneRepeatCountAndExtraChar) -> Self {
    let r = value.r_is_1.map(|b| b as u16);
    Self::new(r, value.a)
  }
}*/

/// Store `r`, `X`, `nbr`, `a` in `r[PQ]X(nbr)a`.
#[derive(Debug)]
pub struct VariableLenghtArrayInfo {
  /// Value is 0 et Some(false), else it is 1.
  r_is_1: Option<bool>,
  /// Data type of the array elements
  data_type: VariableLenghtArrayDataType,
  /// Maximum number of element in the array
  max_len: u16,
  /// Extra char (?)
  a: Option<u8>,
}
impl VariableLenghtArrayInfo {
  pub fn new(
    r_is_1: Option<bool>,
    data_type: VariableLenghtArrayDataType,
    max_len: u16,
    a: Option<u8>,
  ) -> Self {
    Self {
      r_is_1,
      data_type,
      max_len,
      a,
    }
  }
  fn to_string_with(&self, letter: u8) -> String {
    match (self.r_is_1, self.a) {
      (None, None) => format!(
        "{}{}({})",
        letter as char,
        self.data_type.char(),
        self.max_len
      ),
      (Some(r), None) => format!(
        "{}{}{}({})",
        r as u16,
        letter as char,
        self.data_type.char(),
        self.max_len
      ),
      (None, Some(a)) => format!(
        "{}{}({}){}",
        letter as char,
        self.data_type.char(),
        self.max_len,
        a as char
      ),
      (Some(r), Some(a)) => format!(
        "{}{}{}({}){}",
        r as u16,
        letter as char,
        self.data_type.char(),
        self.max_len,
        a as char
      ),
    }
  }
  pub fn is_repeat_count_eq_1(&self) -> bool {
    self.r_is_1.unwrap_or(true)
  }
  pub fn data_type(&self) -> VariableLenghtArrayDataType {
    self.data_type
  }
  pub fn max_len(&self) -> u16 {
    self.max_len
  }
}

/*
impl TryFrom<RepeatCountAndExtraChar> for ZeroOrOneRepeatCountAndExtraChar {
  type Error = Error;

  fn try_from(value: RepeatCountAndExtraChar) -> Result<Self, Self::Error> {
    match value.r {
      Some(1) => Ok(Self::new(Some(true), value.a)),
      Some(0) => Ok(Self::new(Some(false), value.a)),
      None => Ok(Self::new(None, value.a)),
      Some(r) => Err(new_0_or_1_repeatcount(r)),
    }
  }
}*/

#[derive(Debug, Clone, Copy)]
pub enum VariableLenghtArrayDataType {
  /// Logical (bool)
  L,
  // Bit encoded on bytes
  // X,
  /// Unsigned Byte (u8)
  B,
  /// Short integer (i16)
  I,
  /// Integer (i32)
  J,
  /// Long integer (i64)
  K,
  /// Character ASCII (u8)
  A,
  /// Float (f32)
  E,
  /// Double (f64)
  D,
  /// Complex f32 (f32, f32)
  C,
  /// Complex f64 (f64, f64)
  M,
}
impl VariableLenghtArrayDataType {
  pub fn char(&self) -> char {
    match &self {
      Self::L => 'L',
      // Self::X => 'X',
      Self::B => 'B',
      Self::I => 'I',
      Self::J => 'J',
      Self::K => 'K',
      Self::A => 'A',
      Self::E => 'E',
      Self::D => 'D',
      Self::C => 'C',
      Self::M => 'M',
    }
  }
  pub fn from_char(c: u8) -> Result<Self, Error> {
    match c {
      b'L' => Ok(Self::L),
      // b'X' => Ok(Self::X),
      b'B' => Ok(Self::B),
      b'I' => Ok(Self::I),
      b'J' => Ok(Self::J),
      b'K' => Ok(Self::K),
      b'A' => Ok(Self::A),
      b'E' => Ok(Self::E),
      b'D' => Ok(Self::D),
      b'C' => Ok(Self::C),
      b'M' => Ok(Self::M),
      _ => Err(new_unexpected_value_list(
        &["L", "X", "B", "I", "J", "K", "A", "E", "D", "C", "M"],
        &[c],
      )),
    }
  }
}
impl FromStr for VariableLenghtArrayDataType {
  type Err = Error;
  fn from_str(s: &str) -> Result<Self, Self::Err> {
    if s.len() == 1 {
      Self::from_char(s.as_bytes()[0])
    } else {
      Err(new_unexpected_value_list(
        &["L", "X", "B", "I", "J", "K", "A", "E", "D", "C", "M"],
        s.as_ref(),
      ))
    }
  }
}

#[derive(Debug)]
pub enum TFormValue {
  /// Logical (bool)
  L(RepeatCountAndExtraChar),
  /// Bit encoded on bytes
  X(RepeatCountAndExtraChar),
  /// Unsigned Byte (u8)
  B(RepeatCountAndExtraChar),
  /// Short integer (i16)
  I(RepeatCountAndExtraChar),
  /// Integer (i32)
  J(RepeatCountAndExtraChar),
  /// Long integer (i64)
  K(RepeatCountAndExtraChar),
  /// Character ASCII (u8)
  A(RepeatCountAndExtraChar),
  /// Float (f32)
  E(RepeatCountAndExtraChar),
  /// Double (f64)
  D(RepeatCountAndExtraChar),
  /// Complex f32 (f32, f32)
  C(RepeatCountAndExtraChar),
  /// Complex f64 (f64, f64)
  M(RepeatCountAndExtraChar),
  /// Array descriptor 32-bit (u32)
  P(VariableLenghtArrayInfo),
  /// Array descriptor 64-bit (u64)
  Q(VariableLenghtArrayInfo),
}

impl TFormValue {
  /// Number of stored bytes in one row. For variable-length columns this
  /// counts only the descriptor, since the array data are in the heap.
  pub fn stored_byte_len(&self) -> u64 {
    match self {
      Self::X(x) => u64::from(x.repeat_count()).div_ceil(8),
      Self::L(r) | Self::B(r) | Self::A(r) => u64::from(r.repeat_count()),
      Self::I(r) => 2 * u64::from(r.repeat_count()),
      Self::J(r) | Self::E(r) => 4 * u64::from(r.repeat_count()),
      Self::K(r) | Self::D(r) | Self::C(r) => 8 * u64::from(r.repeat_count()),
      Self::M(r) => 16 * u64::from(r.repeat_count()),
      Self::P(p) => 8 * u64::from(p.is_repeat_count_eq_1()),
      Self::Q(q) => 16 * u64::from(q.is_repeat_count_eq_1()),
    }
  }
}

impl FromStr for TFormValue {
  type Err = Error;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    let s = s.trim_end_matches(' ');
    let bytes = s.as_bytes();
    let il = bytes
      .iter()
      .take_while(|byte| byte.is_ascii_digit())
      .count();
    let layout_error = || new_unexpected_value("(\\d+)?[LXBIJKAEDCM]\\D?", s);
    let main_dt = *bytes.get(il).ok_or_else(layout_error)?;
    let r = if il == 0 {
      None
    } else {
      Some(s[..il].parse::<u32>().map_err(|_| layout_error())?)
    };
    if main_dt == b'P' || main_dt == b'Q' {
      let heap_error = || new_unexpected_value("(\\d+)?[PQ][LXBIJKAEDCM](len)\\D?", s);
      let repeat = r.map(u16::try_from).transpose().map_err(|_| heap_error())?;
      let is_r_1 = match repeat {
        Some(1) => Some(true),
        Some(0) => Some(false),
        None => None,
        Some(r) => return Err(new_0_or_1_repeatcount(r)),
      };
      let [array_dt, b'(', rest @ ..] = &bytes[il + 1..] else {
        return Err(heap_error());
      };
      let array_dt = VariableLenghtArrayDataType::from_char(*array_dt)?;
      let end = rest.iter().take_while(|byte| byte.is_ascii_digit()).count();
      let max_len = str::from_utf8(&rest[..end])
        .map_err(|_| heap_error())?
        .parse::<u16>()
        .map_err(|_| heap_error())?;
      let a = match &rest[end..] {
        [b')'] => None,
        [b')', suffix] if suffix.is_ascii_alphabetic() => Some(*suffix),
        _ => return Err(heap_error()),
      };
      let info = VariableLenghtArrayInfo::new(is_r_1, array_dt, max_len, a);
      if main_dt == b'P' {
        Ok(Self::P(info))
      } else {
        Ok(Self::Q(info))
      }
    } else {
      let a = match &bytes[il + 1..] {
        [] => None,
        [suffix] if suffix.is_ascii_alphabetic() => Some(*suffix),
        _ => return Err(layout_error()),
      };
      let rcec = RepeatCountAndExtraChar::new(r, a);
      let form = match main_dt {
        b'L' => Self::L(rcec),
        b'X' => Self::X(rcec),
        b'B' => Self::B(rcec),
        b'I' => Self::I(rcec),
        b'J' => Self::J(rcec),
        b'K' => Self::K(rcec),
        b'A' => Self::A(rcec),
        b'E' => Self::E(rcec),
        b'D' => Self::D(rcec),
        b'C' => Self::C(rcec),
        b'M' => Self::M(rcec),
        _ => return Err(layout_error()),
      };
      if form.stored_byte_len() > u64::from(u32::MAX) {
        return Err(new_unexpected_value(
          "fixed TFORM byte length representable in NAXIS1",
          s,
        ));
      }
      Ok(form)
    }
  }
}

impl Display for TFormValue {
  fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
    f.write_str(
      match self {
        Self::L(e) => e.to_string_with(b'L'),
        Self::X(e) => e.to_string_with(b'X'),
        Self::B(e) => e.to_string_with(b'B'),
        Self::I(e) => e.to_string_with(b'I'),
        Self::J(e) => e.to_string_with(b'J'),
        Self::K(e) => e.to_string_with(b'K'),
        Self::A(e) => e.to_string_with(b'A'),
        Self::E(e) => e.to_string_with(b'E'),
        Self::D(e) => e.to_string_with(b'D'),
        Self::C(e) => e.to_string_with(b'C'),
        Self::M(e) => e.to_string_with(b'M'),
        Self::P(e) => e.to_string_with(b'P'),
        Self::Q(e) => e.to_string_with(b'Q'),
      }
      .as_str(),
    )
  }
}

#[derive(Debug)]
pub struct TFormn {
  pub n: u16,
  pub value: TFormValue,
}
impl TFormn {
  /// # Params
  /// * `n` the `TFORMn` number in `[1, TFIELD]`.
  /// * `value` value associated to this `TFORMn` keyword, i.e. column data type
  pub fn new(n: u16, value: TFormValue) -> Self {
    Self { n, value }
  }

  /// Column number starts at 1.
  pub fn col_nbr(&self) -> u16 {
    self.n
  }
  pub fn tform_type(&self) -> &TFormValue {
    &self.value
  }
}

impl DynValueKwr for TFormn {
  const KW_PREFIX: &'static [u8] = b"TFORM";

  fn n(&self) -> u16 {
    self.n
  }

  fn check_value(&self, _kwr_value_comment: &[u8; 70]) -> Result<(), Error> {
    unreachable!() // not supposed to be called
  }

  fn from_value_comment(n: u16, kwr_value_comment: &[u8; 70]) -> Result<Self, Error> {
    FreeFormat::parse_string_value_no_quote(kwr_value_comment)
      .and_then(|(val, _comment)| val.parse::<TFormValue>().map(|v| Self::new(n, v)))
  }

  fn write_kw_record<'a, I>(&self, dest_kwr_it: &mut I) -> Result<(), Error>
  where
    I: Iterator<Item = Result<&'a mut [u8; 80], Error>>,
  {
    let comment = format!("Column {} data type", self.n);
    FreeFormatWrite::write_string_value_kw_record(
      dest_kwr_it,
      &Self::keyword(self.n),
      self.value.to_string().as_str(),
      Some(comment.as_str()),
    )
  }
}

#[cfg(test)]
mod tests {
  use super::TFormValue;

  #[test]
  fn parses_tform_with_or_without_optional_suffix() {
    for form in [
      "E",
      "32X",
      "65536X",
      "0I",
      "1PE(123)",
      "QJ(10)",
      "12AB",
      "1PE(123)C",
    ] {
      assert_eq!(form.parse::<TFormValue>().unwrap().to_string(), form);
    }
    for (form, normalized) in [("E       ", "E"), ("1PE(12) ", "1PE(12)")] {
      assert_eq!(form.parse::<TFormValue>().unwrap().to_string(), normalized);
    }
  }

  #[test]
  fn malformed_tform_returns_an_error() {
    for form in [
      "",
      "12",
      "PE(65536)",
      "PE(123",
      "PE()",
      "PE(1)AB",
      "3J3",
      "PE(1)3",
    ] {
      assert!(form.parse::<TFormValue>().is_err(), "{form}");
    }
  }
}
