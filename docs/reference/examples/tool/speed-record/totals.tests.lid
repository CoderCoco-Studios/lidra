tests for Totals

const whole_year = year()

speed "adding up, with the year made beforehand" { total(whole_year) }

test total(whole_year) == 14026950
