tests for Payments

export mock Bank at "https://bank.example.com" {
  state paid: List<Payment> = []

  action answer(request: Request) -> Answer {
    const asked: Payment = Json.read(request.body.to_text())
    const known = paid.any(fn(old) { old.order == asked.order })
    if not known { paid = paid.add(asked) }
    Answer.text("paid")
  }
}
