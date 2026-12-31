goal Users "Greet a user by the name they chose."
  rule guests_welcome "Somebody without a nickname is greeted by their login."

module Users for Users

type User {
  login: Text
  nickname: Option<Text>
}

error NoSuchUser(login: Text) "Nobody is called {login}."

const users = [
  User(login: "ann", nickname: Some("Annie")),
  User(login: "bo", nickname: None),
]

fn find(login: Text) -> User fails NoSuchUser {
  users.find(fn(user) { user.login == login }) else fail NoSuchUser(login)
}

fn greeting(login: Text) -> Text fails NoSuchUser
  keeps guests_welcome
{
  const user = try find(login)
  "Hello, {user.nickname else user.login}!"
}
test greeting("ann") == "Hello, Annie!"
test guests_welcome: greeting("bo") == "Hello, bo!"
test greeting("cy") fails NoSuchUser("cy")

fn main(terminal: Terminal) {
  for login in ["ann", "bo", "cy"] {
    match greeting(login) {
      words => terminal.print(words)
      NoSuchUser as problem => terminal.print(problem.message)
    }
  }
}
