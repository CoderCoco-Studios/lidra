packages for Shop
  app "com.example.shop" 1.2.0
    name "Corner Shop"
    icon "shop.png"
  publishes "ben/shop" 1.2.0
    license "MIT"
    module Extras
    withdrawn 1.1.0 "It named two pages alike."
  needs lidra 0.2
  version 1.2.0
  needs node 22.24 exactly
  builds page
  builds linux, windows
  exports js "shop-names"
  exports python
  lidra "ann/colors" 1.2.0 from "../../lidra-packages/ann/colors"
  js "slugify" 1.6.9
    scripts "It has none, and this line shows where one would stand."
