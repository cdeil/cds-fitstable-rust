use super::*;
use crate::{
  common::keywords::tables::bintable::tform::RepeatCountAndExtraChar,
  hdu::xtension::bintable::{
    field::Field,
    read::{
      deser::{DeserializeSeed, sliceheap::DeserializerWithHeap},
      visitor::field::FieldVisitor,
    },
    schema::FieldSchema,
  },
};

fn read_field(
  form: TFormValue,
  scale: Option<f64>,
  offset: Option<UIF64>,
  null: Option<i64>,
  bytes: &[u8],
) -> Field {
  let column = BinTableColumnHeader {
    tform: Some(TFormn::new(1, form)),
    tscal: scale.map(|v| TScal::new(1, v)),
    tzero: offset.map(|v| TZero::new(1, v)),
    tnull: null.map(|v| TNull::new(1, v)),
    ..Default::default()
  };
  let schema = FieldSchema::new(0, column.schema().unwrap());
  assert_eq!(schema.schema.stored_byte_len(), bytes.len());
  schema
    .deserialize(&mut DeserializerWithHeap::new(bytes, &[]), FieldVisitor {})
    .unwrap()
}

fn repeat(count: u16) -> RepeatCountAndExtraChar {
  RepeatCountAndExtraChar::default().with_r(count)
}

#[test]
fn tscal_only_scales_fixed_scalars() {
  let actual = read_field(
    TFormValue::D(repeat(1)),
    Some(2.5),
    None,
    None,
    &8_f64.to_be_bytes(),
  );
  assert!(matches!(actual, Field::Double(v) if v == 20.0));

  let actual = read_field(TFormValue::B(repeat(1)), Some(0.5), None, None, &[208]);
  assert!(matches!(actual, Field::Float(v) if v == 104.0));
}

#[test]
fn tzero_only_offsets_fixed_vectors() {
  let bytes: Vec<_> = [-5.0_f32, 0.0, 9.0, f32::NAN]
    .into_iter()
    .flat_map(f32::to_be_bytes)
    .collect();
  let actual = read_field(
    TFormValue::E(repeat(4)),
    None,
    Some(UIF64::F64(0.125)),
    None,
    &bytes,
  );
  let Field::FloatArray(values) = actual else {
    panic!("expected a float array");
  };
  assert_eq!(&values[..3], &[-4.875, 0.125, 9.125]);
  assert!(values[3].is_nan());
}

#[test]
fn scaled_integer_scalars_mask_stored_nulls() {
  let byte = |raw| {
    read_field(
      TFormValue::B(repeat(1)),
      Some(0.125),
      Some(UIF64::F64(4.0)),
      Some(255),
      &[raw],
    )
  };
  assert!(matches!(byte(255), Field::Float(v) if v.is_nan()));
  assert!(matches!(byte(128), Field::Float(v) if v == 20.0));

  let long = |raw: i64| {
    read_field(
      TFormValue::K(repeat(1)),
      Some(0.5),
      None,
      Some(9_007_199_254_740_993),
      &raw.to_be_bytes(),
    )
  };
  assert!(matches!(long(9_007_199_254_740_993), Field::Double(v) if v.is_nan()));
  assert!(matches!(long(9_007_199_254_740_992), Field::Double(v) if v == 4_503_599_627_370_496.0));
}

#[test]
fn scaled_integer_vectors_mask_stored_nulls() {
  let bytes: Vec<_> = [-32768_i16, 0, 200]
    .into_iter()
    .flat_map(i16::to_be_bytes)
    .collect();
  let actual = read_field(
    TFormValue::I(repeat(3)),
    None,
    Some(UIF64::F64(0.5)),
    Some(-32768),
    &bytes,
  );
  let Field::FloatArray(values) = actual else {
    panic!("expected a scaled short array");
  };
  assert!(values[0].is_nan());
  assert_eq!(&values[1..], &[0.5, 200.5]);

  let bytes: Vec<_> = [-77_i32, 42, 0]
    .into_iter()
    .flat_map(i32::to_be_bytes)
    .collect();
  let actual = read_field(TFormValue::J(repeat(3)), Some(2.0), None, Some(-77), &bytes);
  let Field::DoubleArray(values) = actual else {
    panic!("expected a scaled integer array");
  };
  assert!(values[0].is_nan());
  assert_eq!(&values[1..], &[84.0, 0.0]);
}

#[test]
fn standard_signed_and_unsigned_offsets_keep_integer_types_and_nulls() {
  let byte = |raw| {
    read_field(
      TFormValue::B(repeat(1)),
      None,
      Some(UIF64::I64(-128)),
      Some(255),
      &[raw],
    )
  };
  assert!(matches!(byte(255), Field::NullableByte(None)));
  assert!(matches!(byte(0), Field::NullableByte(Some(-128))));

  let bytes: Vec<_> = [-32768_i16, 0, 32767]
    .into_iter()
    .flat_map(i16::to_be_bytes)
    .collect();
  let short = read_field(
    TFormValue::I(repeat(3)),
    None,
    Some(UIF64::U64(32768)),
    Some(-32768),
    &bytes,
  );
  assert!(matches!(short, Field::NullableUnsignedShortArray(v)
    if v == vec![None, Some(32768), Some(65535)]));

  let int = read_field(
    TFormValue::J(repeat(1)),
    None,
    Some(UIF64::U64(2_147_483_648)),
    None,
    &12_i32.to_be_bytes(),
  );
  assert!(matches!(int, Field::UnsignedInt(2_147_483_660)));

  let long = read_field(
    TFormValue::K(repeat(1)),
    Some(1.0),
    Some(UIF64::U64(9_223_372_036_854_775_808)),
    None,
    &12_i64.to_be_bytes(),
  );
  assert!(matches!(
    long,
    Field::UnsignedLong(9_223_372_036_854_775_820)
  ));
}

#[test]
fn an_unsigned_offset_with_nonunit_scale_is_general_scaling() {
  let actual = read_field(
    TFormValue::I(repeat(1)),
    Some(0.5),
    Some(UIF64::U64(32768)),
    None,
    &(-20_i16).to_be_bytes(),
  );
  assert!(matches!(actual, Field::Float(v) if v == 32758.0));
}

#[test]
fn scaled_columns_ignore_nulls_outside_their_stored_type() {
  let byte = read_field(TFormValue::B(repeat(1)), Some(0.5), None, Some(-1), &[255]);
  assert!(matches!(byte, Field::Float(127.5)));

  let bytes: Vec<_> = [-1_i32, 0].into_iter().flat_map(i32::to_be_bytes).collect();
  let int = read_field(
    TFormValue::J(repeat(2)),
    None,
    Some(UIF64::F64(0.5)),
    Some(4_294_967_295),
    &bytes,
  );
  assert!(matches!(int, Field::DoubleArray(values) if values == vec![-0.5, 0.5]));
}
