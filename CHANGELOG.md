# Changelog

## 0.2.1

- The crates now live in https://github.com/randlee/sc-error, with their history.
- Fixed: a row did not compile when a parameter had the name of a class and another parameter had that name with an
  underscore, such as `A(status: i32, status_: i32)` with a class `status`.
- Fixed: a row did not compile when a parameter had the name of a constant, such as a code, `ALL` or a constant in your module
  with a capital letter in its name.
- The package contains the catalog schema, `schema/catalog-1.json`.
- The guide tells apart `#[detail]`, the `details { }` clause and the `Detail` trait, and says that zero and empty text are written.

## 0.2.0

The first version with the generator. Published from sc-compose; its changes are in the
[sc-compose changelog](https://github.com/randlee/sc-compose/blob/develop/CHANGELOG.md), under 1.11.0.
