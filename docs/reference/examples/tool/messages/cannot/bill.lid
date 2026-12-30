goal Bill "Split a restaurant bill fairly."
  rule no_one_free "Nobody pays nothing while another pays more than a cent."

module Bill for Bill

fn spread(shares: List<Int>) -> Int
  keeps no_one_free
{
  (shares.max() else 0) - (shares.min() else 0)
}
test no_one_free: spread([3, 4]) == 1
