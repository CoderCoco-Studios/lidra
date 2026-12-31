from shapes import MOST, ORIGIN, Circle, Color, Email, EmailHasAt, Point, farthest, mail

print(mail(Email("ann@example.com")))

try:
    Email("nobody")
except EmailHasAt as error:
    print("EmailHasAt |", error)

print(farthest(points=[Point(x=1, y=2), Point(x=3, y=4)]))
print(farthest(points=[]))
print(ORIGIN, MOST, Color.RED, Circle(at=ORIGIN, size=2.0))
