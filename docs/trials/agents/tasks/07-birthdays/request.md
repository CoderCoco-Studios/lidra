Write `birthdays.lid`. It reads `people.json` in the current folder, a list such as

    [{"name": "Ann", "born": "1990-03-01"}, {"name": "Bo", "born": "2000-12-31"}]

and is run with a date: `lidra run birthdays.lid 2026-12-30`. It prints everybody's next
birthday, the soonest first, and people with the same day in the order of the file:

    Bo turns 26 in 1 day
    Ann turns 37 in 61 days

A birthday on the date itself is `today`, as in `Bo turns 26 today`. Somebody born on
February 29 has their birthday on February 28 in years without a 29th. Nobody is born after the date
given. Without a date it uses today's.

If the file is missing, is not such a list, or the date is not a date, it says so on
standard error and ends with exit code 1.
