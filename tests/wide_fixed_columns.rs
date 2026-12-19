use fitstable::{
  common::keywords::tables::bintable::tform::TFormValue,
  hdu::{
    header::{HDUHeader, builder::r#impl::bintable::Bintable},
    xtension::bintable::{
      field::Field,
      read::{deser::sliceheap::DeserializerWithHeap, visitor::field::FieldVisitor},
      schema::Schema,
    },
  },
  read::slice::HDUIterator,
};

const FLOATS: usize = 96 * 160 * 6;
const TRAILING_COL: usize = FLOATS * size_of::<f32>();
const ROW_WIDTH: usize = TRAILING_COL + size_of::<i16>();
const FITS_BLOCK: usize = 2880;

fn header(file: &mut Vec<u8>, cards: &[(&str, &str)]) {
  for (key, value) in cards {
    file.extend(format!("{key:<8}= {value:<70}").as_bytes());
  }
  file.extend(format!("{:<80}", "END").as_bytes());
  file.resize(file.len().next_multiple_of(FITS_BLOCK), b' ');
}

fn fixture(repeat: usize, dims: &str, declared_width: usize) -> Vec<u8> {
  let mut file = Vec::new();
  header(
    &mut file,
    &[
      ("SIMPLE", "                   T"),
      ("BITPIX", "                   8"),
      ("NAXIS", "                   0"),
      ("EXTEND", "                   T"),
    ],
  );
  header(
    &mut file,
    &[
      ("XTENSION", "'BINTABLE'"),
      ("BITPIX", "                   8"),
      ("NAXIS", "                   2"),
      ("NAXIS1", &format!("{declared_width:>20}")),
      ("NAXIS2", "                   2"),
      ("PCOUNT", "                   0"),
      ("GCOUNT", "                   1"),
      ("TFIELDS", "                   2"),
      ("TFORM1", &format!("'{repeat}E  '")),
      ("TDIM1", dims),
      ("TFORM2", "'I       '"),
    ],
  );
  for row in 0..2 {
    for index in 0..repeat {
      file.extend(((row * repeat + index) as f32).to_be_bytes());
    }
    file.extend(if row == 0 { 14i16 } else { -73i16 }.to_be_bytes());
  }
  file.resize(file.len().next_multiple_of(FITS_BLOCK), 0);
  file
}

#[test]
fn round_trips_wide_fixed_arrays_and_trailing_column() {
  let form = "92160E".parse::<TFormValue>().unwrap();
  assert_eq!(form.to_string(), "92160E");
  let mut copied = Vec::new();
  let original = fixture(FLOATS, "'(96,160,6)'", ROW_WIDTH);
  for hdu in HDUIterator::<Bintable>::from_slice(&original) {
    hdu.unwrap().copy_hdu(&mut copied).unwrap();
  }
  assert_eq!(copied, original);

  let table = HDUIterator::<Bintable>::from_slice(&copied)
    .nth(1)
    .unwrap()
    .unwrap();
  let HDUHeader::BinTable(description) = table.parsed_header() else {
    panic!("expected binary table");
  };
  let schema = description.build_row_schema();
  let fields = schema.fields_schemas();
  assert_eq!(fields.len(), 2);
  assert!(matches!(fields[0].schema, Schema::FloatArray(_)));
  assert_eq!(fields[0].schema.stored_byte_len(), TRAILING_COL);
  assert_eq!(fields[1].starting_byte, TRAILING_COL);

  for (index, row) in table.data().chunks_exact(ROW_WIDTH).enumerate() {
    let row = schema
      .deserialize(
        &mut DeserializerWithHeap::new(row, &[]),
        &mut FieldVisitor {},
        FieldVisitor {},
      )
      .unwrap();
    let [Field::FloatArray(values), Field::Short(trailing)] = row.as_slice() else {
      panic!("expected two typed columns");
    };
    assert_eq!(values.len(), FLOATS);
    for (offset, &value) in values.iter().enumerate() {
      assert_eq!(value, (index * FLOATS + offset) as f32);
    }
    assert_eq!(*trailing, [14, -73][index]);
  }
}

#[test]
fn rejects_columns_wider_than_the_declared_row() {
  let file = fixture(12, "'(12)'", 12 * size_of::<f32>());
  let table = HDUIterator::<Bintable>::from_slice(&file).nth(1).unwrap();
  assert!(table.is_err());
}

#[cfg(feature = "vot")]
#[test]
fn round_trips_wide_fixed_dimensions_through_votable() {
  use fitstable::hdu::xtension::bintable::header::BinTableColumnHeader;
  use votable::field::ArraySize;

  let original = fixture(FLOATS, "'(96,160,6)'", ROW_WIDTH);
  let table = HDUIterator::<Bintable>::from_slice(&original)
    .nth(1)
    .unwrap()
    .unwrap();
  let HDUHeader::BinTable(description) = table.parsed_header() else {
    panic!("expected binary table");
  };
  let fits_column = &description.cols()[0];
  let field = fits_column.to_vot_field(1).unwrap();
  let expected = ArraySize::FixedND {
    sizes: vec![96, 160, 6],
  };
  assert_eq!(field.arraysize.as_ref(), Some(&expected));

  let mut restored = BinTableColumnHeader::default();
  restored.merge(0, &field, false);
  assert_eq!(restored.schema(), fits_column.schema());
  assert_eq!(restored.to_vot_field(1).unwrap().arraysize, Some(expected));

  for sizes in [vec![70_000, 2], vec![2048, 2048, 2048]] {
    let unsupported = field.clone().set_arraysize(ArraySize::FixedND { sizes });
    let mut rejected = BinTableColumnHeader::default();
    rejected.merge(0, &unsupported, false);
    assert!(rejected.schema().is_none());
  }
}
