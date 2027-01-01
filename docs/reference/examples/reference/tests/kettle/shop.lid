module Shop "Sell kettles."

import Order from Kettle

export fn label(order: Order) -> Text { "{order.count} x kettle ({order.id})" }
