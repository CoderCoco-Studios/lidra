goal Totals "Add up a year of orders."
  rule adds_all "Every order is counted once."

module Totals for Totals

type Order {
  day: Int
  cents: Int
}

fn year() -> List<Order> {
  var orders: List<Order> = []
  for day in 1 to 365 {
    for nth in 1 to 20 { orders = orders.add(Order(day, cents: day * nth)) }
  }
  orders
}

fn total(orders: List<Order>) -> Int
  keeps adds_all
{
  orders.map(fn(order) { order.cents }).sum()
}
test adds_all: total([Order(day: 1, cents: 5), Order(day: 2, cents: 7)]) == 12

fn by_day(orders: List<Order>) -> Map<Int, Int> {
  var days: Map<Int, Int> = [:]
  for order in orders {
    days[order.day] = (days[order.day] else 0) + order.cents
  }
  days
}
test by_day([Order(day: 1, cents: 5), Order(day: 1, cents: 7)]) == [1: 12]

speed "a year of orders, added up" { total(year()) }

speed "a year of orders, by day" { by_day(year()) }

fn main(terminal: Terminal) { terminal.print("{total(year())}") }
