module Named "Show two named types that do not mix."

type CustomerId: Text "Who bought."

type OrderId: Text "What was bought."

fn find(order: OrderId) -> Text { order.value }

fn lost(customer: CustomerId) -> Text { find(customer) }

fn plain() -> Text { find("A-17") }
