typings for js "postbox"

type Transporter

type Mail {
  address: Text
  about: Text
}

fn connect(host: Text) -> Transporter

fn Transporter.send_mail(mail: Mail)
fn Transporter.count() -> Int
