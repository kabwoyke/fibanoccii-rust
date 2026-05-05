
fn main() {

    let mut previous = 0;
    let mut peak = 1;
    let mut next_squence:i32;

    let mut  iteration = 0;
 
    while iteration < 5 {


        next_squence = previous + peak;

        previous = peak;

        peak = next_squence;

        

        // println!("{} , {}" , previous , peak);

        println!("{}" , next_squence);

        iteration += 1;

       

    }


}
