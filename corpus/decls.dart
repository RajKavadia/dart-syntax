class Greeter extends Object with Greeting implements Named {
  final String name;
  void hello(String title) {
    if (name != '') {
      return;
    }
  }
  int get size => 1;
}

mixin Greeting on Object {
  int get size;
}

enum Color {
  red,
  blue,
}

int add(int a, int b) {
  return a + b;
}

var count = 1;
final String label = 'hi';

class Box<T> {
  T item;
}

List<String> ids;
