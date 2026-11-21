#[derive(Debug, Clone)]
pub struct Student {
    id: u32,
    name: String,
    scores: Vec<f64>,
}

impl Student {
    pub fn new(id: u32, name: String) -> Student {
        Student {
            id,
            name,
            scores: Vec::new(),
        }
    }

    pub fn add_score(&mut self, score: f64) -> Result<(), String> {
      if!(0.0 ..= 10.0).contains(&score){
        return Err(format!("Điểm {score} phải nằm trong khoảng 0 đến 10"));
      }
        self.scores.push(score); // Chỉ cần push bình thường
        Ok(()) // Trả về Ok nếu thành công
    }
    pub fn average(&self) -> Option<f64> {
        if self.scores.is_empty() {
            None
        } else {
            let sum: f64 = self.scores.iter().sum();
            Some(sum / self.scores.len() as f64)
        }
    }
}
  
pub fn find_student(students: &[Student],id: u32) -> Option<&Student>{
  students.iter().find(|student| student.id == id)
}

pub fn list_students(students: &[Student]){
  if students.is_empty(){
    println!("Danh sách sinh viên đang trống.");
    return;
  }

  for student in students{
    println!("{} | {} | Điểm: {:?}", student.id,student.name,student.scores);
  }
}

pub fn sort_students(students: &mut [Student]){
  students.sort_by(|a: &Student,b: &Student | {
    let avg_a:f64 = a.average().unwrap_or(f64::NEG_INFINITY);
    let avg_b:f64 = b.average().unwrap_or(f64::NEG_INFINITY);

    avg_b.total_cmp(&avg_a)
  })
}

pub fn show_statistics(students: &[Student]){
  let averages: Vec<f64> = students.iter().filter_map(|student| student.average()).collect();

  let passed = averages.iter().filter(|&&avg| avg>= 5.0).count();
  let failed = averages.len() - passed;
  let ungraded  =students.len()-averages.len();

  println!("Đat: {passed}");
  println!("Không Đạt: {failed}");
  println!("Chưa có điểm: {ungraded}");

  if averages.is_empty(){
    println!("Điểm trung bình chung: chưa có dữ liệu");
  } else {
    let sum:f64 = averages.iter().sum();
    let overall = sum/averages.len() as f64;
    println!("Điểm trung bình chung: {overall:.2}")
  }
}

#[cfg(test)]
mod test {
use crate::student;

use super::{Student, find_student};
  
  #[test]
  fn accepts_scores_at_both_boundaries(){
    let mut student = Student::new(101,String::from("An"));

    assert!(student.add_score(0.0).is_ok());
    assert!(student.add_score(10.0).is_ok());
  }

  #[test]
  fn rejects_invailid_without_saving_them(){
    let mut student= Student::new(101,String::from("An"));

    assert!(student.add_score(-1.0).is_err());
    assert!(student.add_score(11.0).is_err());
    assert!(student.scores.is_empty());
  }

  #[test]
  fn averge_is_none_when_there_are_on_scores(){
    let student = Student::new(101,String::from("An"));
    assert_eq!(student.average(),None);
  }

  #[test]
  fn calculates_average_of_all_scores()-> Result<(), String>{
    let mut student=Student::new(101, String::from("An"));
    student.add_score(7.0)?;
    student.add_score(8.0)?;

    assert_eq!(student.average(),Some(7.5));
    Ok(())
  }

  #[test]
  fn finds_student_by_id(){
    let students = vec![
      Student::new(101,String::from("An")),
      Student::new(102,String::from("Bình")),
    ];

    assert_eq!(
      find_student(&students, 102).map(|student| student.id), Some(102)
    );
    assert!(find_student(&students,999).is_none());
  }
}