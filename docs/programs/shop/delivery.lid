module Delivery in Shop "Get each receipt to its customer."

export error DeliveryFailed(reason: Text) "The receipt could not be sent: {reason}"

export type Courier {
  send: fn(Text) fails DeliveryFailed
}

export fn by_email(net: system.Network) -> Courier {
  Courier(fn(receipt) {
    match net.post(address: "https://mail.example.com/send", body: receipt) {
      _ => {}
      NetworkError as problem => fail DeliveryFailed(problem.message)
    }
  })
}
