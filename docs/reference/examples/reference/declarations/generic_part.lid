goal GenericPart "Show a part asked of a type's parameter."

module GenericPart for GenericPart

type Dated {
  made: Int
}

type Box<T: Dated> {
  item: T
}
