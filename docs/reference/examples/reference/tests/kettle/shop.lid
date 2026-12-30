goal Shop "Sell kettles."

module Shop for Shop

import Order from Kettle

export fn label(order: Order) -> Text { "{order.count} x kettle ({order.id})" }
