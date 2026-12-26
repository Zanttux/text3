#include <iostream>
#include <vector>
// Raw strings use the external scanner.
namespace demo {
template <typename T>
class Stack : public Base<T> {
public:
    explicit Stack(std::size_t n) : items_(n) {}
    auto top() const -> const T& { return items_.back(); }
    void push(T&& v) noexcept { items_.emplace_back(std::move(v)); }
private:
    std::vector<T> items_;
};
static const char* kJson = R"json({"a": [1, 2, 3], "b": "x\n"})json";
static const char* kPlain = R"(no delimiter "quoted" )";
int main(int argc, char** argv) {
    Stack<int> s(4);
    for (auto i = 0; i < argc; ++i) { s.push(i * 2); }
    auto f = [&s](int x) mutable { return s.top() + x; };
    std::cout << f(3) << u8"\u00e9" << '\n';
    return s.top() > 0 ? 0 : 1;
}
}
