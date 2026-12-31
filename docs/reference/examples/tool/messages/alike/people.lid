goal People "Keep the people of a club."

module People for People

type Member {
  name: Text
  street: Text
  town: Text
}

type Guest {
  name: Text
  street: Text
  town: Text
}

fn label(member: Member) -> Text { "{member.name}, {member.town}" }
test label(Member(name: "Ann", street: "Low Road", town: "Bath")) == "Ann, Bath"
