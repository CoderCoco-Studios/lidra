typings for js "lodash" by "@types/lodash 4.17.28"

fn drop_while<T>(array: List<T>, predicate: fn(T) -> Any) -> List<T>

fn sort_by_size "sortBy"(collection: List<Text>, by: fn(Text) -> Int) -> List<Text>
  own "sortBy also takes one function that gives the value to sort by."

fn chunk<T>(array: List<T>, size: Int) -> List<List<T>>
