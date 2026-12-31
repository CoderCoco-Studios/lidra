tests for Basket

import tea from tests Prices

test adds_up {
  step "an empty basket costs nothing" { total([]) == 0 }
  step "two teas and one more" { total([tea(2), tea(1)]) == 1350 }
}
