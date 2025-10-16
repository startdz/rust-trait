trait CanSayHello {
    fn hello(&self) -> String {
        return String::from("Hello");
    }
    fn say_hello(&self) -> String;
    fn say_hello_to(&self, name: &str) -> String;
}

trait CanSayGoodBye {
    fn good_by(&self) -> String;
    fn good_by_to(&self, name: &str) -> String;
}

// super trait
trait CanSay: CanSayHello + CanSayGoodBye {
    // jika ada yang implemetasi CanSay,
    // maka secara tidak langsung harus implementasi juga CanSayHello + CanSayGoodBye
    fn say(&self) {
        println!("{}", self.say_hello());
        println!("{}", self.good_by());
    }
}

struct Person {
    fullname: String,
    address: String,
    age: u8,
}

struct SimplePerson {
    name: String,
}

struct SimpleMan {
    name: String,
}

impl CanSayHello for SimpleMan {
    fn say_hello(&self) -> String {
        format!("Hello, my name is {}", self.name)
    }
    fn say_hello_to(&self, name: &str) -> String {
        format!("Hello, {} my name is {}", name, self.name)
    }
}

impl CanSayGoodBye for SimpleMan {
    fn good_by(&self) -> String {
        format!("Good bye {}", self.name)
    }
    fn good_by_to(&self, name: &str) -> String {
        format!("Good bye {}, from {}", name, self.name)
    }
}

impl CanSay for SimpleMan {}

impl CanSayGoodBye for SimplePerson {
    fn good_by(&self) -> String {
        format!("Goodbayy simple bujang enam {}", self.name)
    }
    fn good_by_to(&self, name: &str) -> String {
        format!("Bujang enam woy {} sini kauuu {}", name, self.name)
    }
}

impl CanSayHello for Person {
    // method konkrit
    fn hello(&self) -> String {
        format!("Bujang enam {}", self.fullname)
    }
    // method implement tidak konkrit
    fn say_hello(&self) -> String {
        format!("Hello, my name is {} ", self.fullname)
    }
    fn say_hello_to(&self, name: &str) -> String {
        format!("Hello, {} my name is {}", name, self.fullname)
    }
}

impl CanSayGoodBye for Person {
    fn good_by(&self) -> String {
        format!("Good bye bujang enam {}", self.fullname)
    }
    fn good_by_to(&self, name: &str) -> String {
        format!(
            "Good byeeeeee kunyukk {} sampai ketemu lagi {}",
            name, self.fullname
        )
    }
}

fn say_hello_trait(person: &impl CanSayHello) {
    // biar aman, gunakan reference &impl agar ownership tidak pindah!.
    println!("say_hello_trait terpanggil");
    println!("{}", person.say_hello());
}

// multiple trait di parameter
// biar sekaligus, gunakan &(..) biar me-wrap referensi
fn hello_and_goodbye(value: &(impl CanSayHello + CanSayGoodBye)) {
    println!("{}", value.say_hello());
    println!("{}", value.good_by());
}

// trait return value
fn create_person(name: String) -> impl CanSayGoodBye {
    SimplePerson { name }
    // kenapa returnya impl CanSayGoodBye ?
    // karena trait SimplePerson meng-implementasi CanSayGoodBye, yang artinya CanSayGoodBye mengadopsi apapun yang di dalam SimplePerson
}

fn main() {
    let person = Person {
        fullname: String::from("Fuad"),
        address: String::from("Bandung"),
        age: 25,
    };
    println!("{}", person.say_hello());
    println!("{}", person.say_hello_to("Jhon"));
    person.say_hello_to("Jhon");
    println!("Address: {}", person.address);
    println!("Age: {}", person.age);

    let konkrit = person.hello();
    println!("{}", konkrit);

    // Karena parameter itu menggunakan &impl Reference, maka value yang dikrim juga harus &person Reference.
    say_hello_trait(&person);
    // kenapa &person ? karena &person meng-implementasi trait dari CanSayHello yang dimana CanSayHello itu di implementasi oleh Person.

    let goodby = person.good_by();
    let goodby_to = person.good_by_to("Jhon");
    println!("{}", goodby);
    println!("{}", goodby_to);
    hello_and_goodbye(&person);

    let simple_person = SimplePerson {
        name: String::from("Donald Trump"),
    };
    let create_simple_person = create_person(String::from("Macronn"));
    let simple_goodby = simple_person.good_by();
    let simple_goodby_to = simple_person.good_by_to("Setanyahu");
    println!("{}", simple_goodby);
    println!("{}", simple_goodby_to);
    println!("{}", create_simple_person.good_by());

    let man = SimpleMan {
        name: String::from("Juanda"),
    };
    man.good_by();
    man.good_by_to("Lucas");
    man.hello();
    man.say_hello();
    man.say_hello_to("Luna");
    man.say();
}

// trait
// trait itu bagaikan interface, artinya sebuah kontrak yang harus di implementasikan dari type nya
// trait berisi field method dan tanpa implementasi konkrit
// buat trait cukup dengan trait aja

// implemetasi trait
// trait bisa digunakan sebagai tipe data, namun perlu ada implementasi konkritnya, misal menggunakan struct atau enum
// untk implmentasi trait, bisa gunakan : impl NamaTrait for NamaType {...}

// trait tidak bisa dibuat instance-nya
// untuk membuat instance dengan tipe data trait, maka kita harus gunakan implementasinya

// default implementation trait
// dalam trait, bisa membuat implementasi konkrit, artinya apa ? artinya ketika trait ini memiliki default implementasi, maka implementasi ini akan berjalan otomatis dari method tersebut.

// trait sebagai parameter
// keuntungan trait adalah sebagai parameter
// ketika di gunakan sebagai parameter, maka bisa gunakan value apapun yang merupakan implementasi dari trait tersebut sebagai value untuk parameternya
// untuk menggunakan trait sebagai parameter, bisa gunakan kata kunci impl NamaTrait pada parameternya
// jika ingin tipe data reference, bisa gunakan &impl NamaTrait.

// multiple trait
// type itu bisa meng-implementasi lebih dari satu trait
// sama juga ketika membuat parameter
// caranya gunakan tanda + kalo di parameter jika ingin menggunakan multiple trait
// impl Trait1 + Trait2 + Trait3 + dst...

// return trait
// selain utk parameter, trait juga bisa di gunakan sebagai return value di function
// namun, trait tidak bisa dibuat instsance-nya secara langsung, maka value yang di kembalikan ialah berupa dalam bentuk implementasi typenya.
// buat return value di trait seperti di parameter impl NamaTrait

// super trait
// bisa dibilang seperti pewarisan/inheritence
// misal ada trait a, lalu b, lalu c, maka super trait ini yang a, karena b dan c itu isinya, begitupula yang b, merupakan super dari c
// jika ada gabungan super trait ini dari type, maka harus semua di implementasi
// cara untk menggambungkan cukup dngan +

#[warn(dead_code)]
struct Bank {
    bank_name: String,
    address: String,
}

#[warn(dead_code)]
impl Bank {
    fn get_bank(&self) {
        println!(
            "Panggil bank dari struct impl Bank {} alamat di {}",
            self.bank_name, self.address
        );
    }
}

#[warn(dead_code)]
trait CanGetBank {
    fn get_bank(&self, nasabah: &str) -> String;
}

impl CanGetBank for Bank {
    fn get_bank(&self, nasabah: &str) -> String {
        format!(
            "Get bank from trait impl Bank {} alamat di. {} atas nama {}",
            self.bank_name, self.address, nasabah
        )
    }
}

#[test]
fn test_conlict_method_name() {
    // conflict nama method yang sama di trait imple dan di struct impl
    // misal ada impl Person say_hello dan trait CanSayHello for Person ada say_hello juga.
    // nah kalo gini harus di pecah cara pemanggilanya dengan :: masing-masing keadaan struct dan atau trait nya.
    let bank = Bank {
        bank_name: String::from("BCA"),
        address: String::from("Jakarta"),
    };
    // cara biar ga bentrok, karena secara kebetulan nama methodnya sama, get_bank
    // jadi harus di sebutkan secara explisit sumber methodnya dari mana
    Bank::get_bank(&bank);
    let get_bank_trait = CanGetBank::get_bank(&bank, "Fuad");

    println!("{}", get_bank_trait);
}
