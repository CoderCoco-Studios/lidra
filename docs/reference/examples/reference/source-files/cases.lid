goal Cases "Show a case of a type that is not imported."

module Cases for Cases

import Order from Orders

fn cash(order: Order) -> Bool {
  match order.payment {
    Cash => true
    Card(_) => false
  }
}
