fn main() {
   // Tu peux faire des tests ici si tu le souhaites.
}

#[cfg(test)]
mod tests {
   #[test]
   fn indexing_tuple() {
       let numbers: (i32, i32, i32) = (1, 2, 3);

       // TODO: Utilise un index de tuple pour accéder au deuxième élément de `numbers`
       // et assigne-le à une variable appelée `second`.
       // let second = ???;
      let second: i32 = numbers.1;
       assert_eq!(second, 2, "Ce n'est pas le 2ème nombre du tuple !");
   }
}
