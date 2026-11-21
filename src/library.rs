use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    fmt, fs,
    io::{self, Write},
};

#[derive(Debug)]
pub(super) enum LibraryError {
    BookNotFound(u32),
    BookAlreadyExists(u32),
    UserNotFound(u32),
    UserAlreadyExists(u32),
    BookAlreadyBorrowed(u32),
    BookNotBorrowed(u32),
    WrongBorrower { book_id: u32, user_id: u32 },
    CannotDeleteBorrowedBook(u32),
    BorrowCountOverflow(u32),
    Io(io::Error),
    Json(serde_json::Error),
}

impl fmt::Display for LibraryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BookNotFound(id) => write!(f, "Không tìm thấy sách có ID {id}"),
            Self::BookAlreadyExists(id) => write!(f, "ID sách {id} đã tồn tại"),
            Self::UserNotFound(id) => write!(f, "Độc giả có ID {id} chưa đăng ký"),
            Self::UserAlreadyExists(id) => write!(f, "ID độc giả {id} đã được đăng ký"),
            Self::BookAlreadyBorrowed(id) => write!(f, "Sách có ID {id} đang được mượn"),
            Self::BookNotBorrowed(id) => write!(f, "Sách có ID {id} chưa được mượn"),
            Self::WrongBorrower { book_id, user_id } => {
                write!(
                    f,
                    "Độc giả {user_id} không phải người đang mượn sách {book_id}"
                )
            }
            Self::CannotDeleteBorrowedBook(id) => {
                write!(f, "Không thể xóa sách {id} đang được mượn")
            }
            Self::BorrowCountOverflow(id) => {
                write!(f, "Số lượt mượn của độc giả {id} vượt giới hạn")
            }
            Self::Io(err) => write!(f, "Lỗi đọc hoặc ghi file: {err}"),
            Self::Json(err) => write!(f, "Lỗi dữ liệu JSON: {err}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
enum BookStatus {
    Available,
    Borrowed { user_id: u32 },
}

#[derive(Debug, Serialize, Deserialize)]
struct Book {
    id: u32,
    title: String,
    author: String,
    status: BookStatus,
}

#[derive(Debug, Serialize, Deserialize)]
struct User {
    id: u32,
    name: String,
    borrow_count: u64,
}

#[derive(Serialize, Deserialize)]
struct Library {
    books: HashMap<u32, Book>,
    users: HashMap<u32, User>,
}

impl Book {
    pub fn create_book(id: u32, title: String, author: String, status: BookStatus) -> Book {
        Book {
            id,
            title,
            author,
            status,
        }
    }
}

impl Library {
    fn add_book(&mut self, id: u32, title: String, author: String) -> Result<(), LibraryError> {
        if self.books.contains_key(&id) {
            return Err(LibraryError::BookAlreadyExists(id));
        }

        self.books.insert(
            id,
            Book::create_book(id, title, author, BookStatus::Available),
        );
        Ok(())
    }

    pub fn update_book(
        &mut self,
        id: u32,
        title: String,
        author: String,
    ) -> Result<(), LibraryError> {
        let book = self
            .books
            .get_mut(&id)
            .ok_or(LibraryError::BookNotFound(id))?;

        book.title = title;
        book.author = author;
        Ok(())
    }

    pub fn find_book(&self, id: u32) -> Option<&Book> {
        self.books.get(&id)
    }

    pub fn register_user(&mut self, id: u32, name: String) -> Result<(), LibraryError> {
        if self.users.contains_key(&id) {
            return Err(LibraryError::UserAlreadyExists(id));
        }

        self.users.insert(
            id,
            User {
                id,
                name,
                borrow_count: 0,
            },
        );
        Ok(())
    }

    pub fn borrow_book(&mut self, book_id: u32, user_id: u32) -> Result<(), LibraryError> {
        let user = self
            .users
            .get_mut(&user_id)
            .ok_or(LibraryError::UserNotFound(user_id))?;

        let book = self
            .books
            .get_mut(&book_id)
            .ok_or(LibraryError::BookNotFound(book_id))?;

        if book.status != BookStatus::Available {
            return Err(LibraryError::BookAlreadyBorrowed(book_id));
        }

        user.borrow_count = user
            .borrow_count
            .checked_add(1)
            .ok_or(LibraryError::BorrowCountOverflow(user_id))?;
        book.status = BookStatus::Borrowed { user_id };
        Ok(())
    }

    pub fn return_book(&mut self, book_id: u32, user_id: u32) -> Result<(), LibraryError> {
        if !self.users.contains_key(&user_id) {
            return Err(LibraryError::UserNotFound(user_id));
        }

        let book = self
            .books
            .get_mut(&book_id)
            .ok_or(LibraryError::BookNotFound(book_id))?;

        match &book.status {
            BookStatus::Borrowed { user_id: borrow_id } if *borrow_id == user_id => {
                book.status = BookStatus::Available;
                Ok(())
            }
            BookStatus::Borrowed { .. } => Err(LibraryError::WrongBorrower { book_id, user_id }),
            BookStatus::Available => Err(LibraryError::BookNotBorrowed(book_id)),
        }
    }

    pub fn delete_book(&mut self, book_id: u32) -> Result<(), LibraryError> {
        let book = self
            .books
            .get(&book_id)
            .ok_or(LibraryError::BookNotFound(book_id))?;

        if matches!(&book.status, BookStatus::Borrowed { .. }) {
            return Err(LibraryError::CannotDeleteBorrowedBook(book_id));
        }

        self.books.remove(&book_id);
        Ok(())
    }

    pub fn search_books(&self, keyword: String) -> Vec<&Book> {
        let keyword = keyword.trim().to_lowercase();

        self.books
            .values()
            .filter(|book| {
                book.title.to_lowercase().contains(&keyword)
                    || book.author.to_lowercase().contains(&keyword)
            })
            .collect()
    }

    pub fn show_statistics(&self) {
        let available = self
            .books
            .values()
            .filter(|book| book.status == BookStatus::Available)
            .count();

        let borrowed = self.books.len() - available;
        println!("Sách đang có: {available}");
        println!("Sách đang mượn: {borrowed}");
        for user in self.users.values() {
            println!(
                "{} | {} | {} lượt mượn",
                user.id, user.name, user.borrow_count
            )
        }
    }

    pub fn save_to_file(&self, path: &str) -> Result<(), LibraryError> {
        let json = serde_json::to_string_pretty(self).map_err(LibraryError::Json)?;
        fs::write(path, json).map_err(LibraryError::Io)
    }
    pub fn load_from_file(path: &str) -> Result<Self, LibraryError> {
        match fs::read_to_string(path) {
            Ok(json) => serde_json::from_str(&json).map_err(LibraryError::Json),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Self {
                books: HashMap::new(),
                users: HashMap::new(),
            }),
            Err(err) => Err(LibraryError::Io(err)),
        }
    }
}

pub(super) fn run(path: &str) -> Result<(), LibraryError> {
    let mut library = Library::load_from_file(path)?;
    match run_menu(&mut library) {
        Ok(()) => {}
        Err(LibraryError::Io(err)) if err.kind() == io::ErrorKind::UnexpectedEof => {}
        Err(err) => return Err(err),
    }
    library.save_to_file(path)
}

fn run_menu(library: &mut Library) -> Result<(), LibraryError> {
    loop {
        println!(
            "\n===== QUẢN LÝ THƯ VIỆN =====\n\
             1. Thêm sách\n\
             2. Sửa sách\n\
             3. Xóa sách\n\
             4. Đăng ký độc giả\n\
             5. Mượn sách\n\
             6. Trả sách\n\
             7. Tìm sách theo tên hoặc tác giả\n\
             8. Thống kê\n\
             9. Tìm sách theo ID\n\
             0. Lưu và thoát"
        );

        let choice = read_text("Chọn: ")?;
        if choice == "0" {
            return Ok(());
        }

        match handle_choice(library, &choice) {
            Ok(()) => {}
            Err(err @ LibraryError::Io(_)) => return Err(err),
            Err(err) => eprintln!("{err}"),
        }
    }
}

fn handle_choice(library: &mut Library, choice: &str) -> Result<(), LibraryError> {
    match choice {
        "1" => {
            let id = read_id("ID sách: ")?;
            let title = read_text("Tên sách: ")?;
            let author = read_text("Tác giả: ")?;
            library.add_book(id, title, author)?;
            println!("Đã thêm sách.");
        }
        "2" => {
            let id = read_id("ID sách: ")?;
            let title = read_text("Tên sách mới: ")?;
            let author = read_text("Tác giả mới: ")?;
            library.update_book(id, title, author)?;
            println!("Đã sửa sách.");
        }
        "3" => {
            let id = read_id("ID sách: ")?;
            library.delete_book(id)?;
            println!("Đã xóa sách.");
        }
        "4" => {
            let id = read_id("ID độc giả: ")?;
            let name = read_text("Tên độc giả: ")?;
            library.register_user(id, name)?;
            println!("Đã đăng ký độc giả.");
        }
        "5" => {
            let book_id = read_id("ID sách: ")?;
            let user_id = read_id("ID độc giả: ")?;
            library.borrow_book(book_id, user_id)?;
            println!("Đã mượn sách.");
        }
        "6" => {
            let book_id = read_id("ID sách: ")?;
            let user_id = read_id("ID độc giả: ")?;
            library.return_book(book_id, user_id)?;
            println!("Đã trả sách.");
        }
        "7" => {
            let keyword = read_text("Từ khóa: ")?;
            let books = library.search_books(keyword);
            if books.is_empty() {
                println!("Không tìm thấy sách.");
            }
            for book in books {
                print_book(book);
            }
        }
        "8" => library.show_statistics(),
        "9" => {
            let id = read_id("ID sách: ")?;
            let book = library
                .find_book(id)
                .ok_or(LibraryError::BookNotFound(id))?;
            print_book(book);
        }
        _ => println!("Lựa chọn không hợp lệ."),
    }
    Ok(())
}

fn read_text(prompt: &str) -> Result<String, LibraryError> {
    print!("{prompt}");
    io::stdout().flush().map_err(LibraryError::Io)?;

    let mut line = String::new();
    let bytes_read = io::stdin().read_line(&mut line).map_err(LibraryError::Io)?;
    if bytes_read == 0 {
        return Err(LibraryError::Io(io::ErrorKind::UnexpectedEof.into()));
    }
    Ok(line.trim().to_owned())
}

fn read_id(prompt: &str) -> Result<u32, LibraryError> {
    loop {
        if let Ok(id) = read_text(prompt)?.parse() {
            return Ok(id);
        }
        println!("ID phải là số nguyên từ 0 đến {}.", u32::MAX);
    }
}

fn print_book(book: &Book) {
    let status = match book.status {
        BookStatus::Available => String::from("Còn sách"),
        BookStatus::Borrowed { user_id } => format!("Đang được độc giả {user_id} mượn"),
    };
    println!("{} | {} | {} | {status}", book.id, book.title, book.author);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn library_with_book_and_user() -> Library {
        let book = Book::create_book(5, "Rust".into(), "An".into(), BookStatus::Available);
        let mut library = Library {
            books: HashMap::from([(book.id, book)]),
            users: HashMap::new(),
        };
        library.register_user(101, "Bình".into()).unwrap();
        library
    }

    #[test]
    fn available_book_can_be_borrowed_and_returned() {
        let mut library = library_with_book_and_user();

        library.borrow_book(5, 101).unwrap();
        assert_eq!(
            library.books[&5].status,
            BookStatus::Borrowed { user_id: 101 }
        );
        assert_eq!(library.users[&101].borrow_count, 1);

        library.return_book(5, 101).unwrap();
        assert_eq!(library.books[&5].status, BookStatus::Available);
        assert_eq!(library.users[&101].borrow_count, 1);
    }

    #[test]
    fn borrowed_book_cannot_be_borrowed_again() {
        let mut library = library_with_book_and_user();
        library.borrow_book(5, 101).unwrap();

        assert!(matches!(
            library.borrow_book(5, 101),
            Err(LibraryError::BookAlreadyBorrowed(5))
        ));
        assert_eq!(library.users[&101].borrow_count, 1);
    }

    #[test]
    fn missing_book_cannot_be_borrowed() {
        let mut library = library_with_book_and_user();

        assert!(matches!(
            library.borrow_book(99, 101),
            Err(LibraryError::BookNotFound(99))
        ));
        assert_eq!(library.users[&101].borrow_count, 0);
    }

    #[test]
    fn unknown_user_cannot_borrow() {
        let mut library = library_with_book_and_user();

        assert!(matches!(
            library.borrow_book(5, 999),
            Err(LibraryError::UserNotFound(999))
        ));
        assert_eq!(library.books[&5].status, BookStatus::Available);
    }

    #[test]
    fn available_book_cannot_be_returned() {
        let mut library = library_with_book_and_user();

        assert!(matches!(
            library.return_book(5, 101),
            Err(LibraryError::BookNotBorrowed(5))
        ));
    }

    #[test]
    fn only_the_borrower_can_return_the_book() {
        let mut library = library_with_book_and_user();
        library.register_user(102, "Chi".into()).unwrap();
        library.borrow_book(5, 101).unwrap();

        assert!(matches!(
            library.return_book(5, 102),
            Err(LibraryError::WrongBorrower {
                book_id: 5,
                user_id: 102
            })
        ));
        assert_eq!(
            library.books[&5].status,
            BookStatus::Borrowed { user_id: 101 }
        );
    }

    #[test]
    fn book_can_be_deleted_only_after_it_is_returned() {
        let mut library = library_with_book_and_user();
        library.borrow_book(5, 101).unwrap();

        assert!(matches!(
            library.delete_book(5),
            Err(LibraryError::CannotDeleteBorrowedBook(5))
        ));
        assert!(library.books.contains_key(&5));

        library.return_book(5, 101).unwrap();
        library.delete_book(5).unwrap();
        assert!(!library.books.contains_key(&5));
    }

    #[test]
    fn borrow_count_overflow_keeps_book_available() {
        let mut library = library_with_book_and_user();
        library.users.get_mut(&101).unwrap().borrow_count = u64::MAX;

        assert!(matches!(
            library.borrow_book(5, 101),
            Err(LibraryError::BorrowCountOverflow(101))
        ));
        assert_eq!(library.books[&5].status, BookStatus::Available);
        assert_eq!(library.users[&101].borrow_count, u64::MAX);
    }
}
