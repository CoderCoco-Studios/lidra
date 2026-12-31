goal BadErrors "Show errors that are refused."

module BadErrors for BadErrors

error Lost(message: Text) "Something was lost."

error Quiet ""

error Stuck(retry: fn() -> Int) "It is stuck."

error Far(days: Int) "{days} days is more than {limit}."
