module GenericPart "Show a part asked of a type's parameter."

type Dated {
  made: Int
}

type Box<T: Dated> {
  item: T
}
