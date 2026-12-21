// Timing driver only. Link against the pinned, unmodified upstream solver.
#include "tdoku.h"
#include <chrono>
#include <cstdio>
#include <fstream>
#include <stdexcept>
#include <string>
#include <vector>

int main(int argc, char** argv) {
    if (argc != 5) throw std::invalid_argument("puzzles.txt start count repeats");
    std::ifstream file(argv[1]);
    std::vector<std::string> grids;
    std::string line;
    while (std::getline(file, line)) {
        if (!line.empty() && line.back() == '\r') line.pop_back();
        if (line.size() != 81 || line.find_first_not_of(".123456789") != std::string::npos)
            throw std::invalid_argument("expected an 81-cell classic grid");
        grids.push_back(line);
    }
    const size_t start = std::stoul(argv[2]), count = std::stoul(argv[3]), repeats = std::stoul(argv[4]);
    if (!count || !repeats || start > grids.size() || count > grids.size()-start)
        throw std::invalid_argument("invalid slice");
    size_t checksum = 0;
    auto begin = std::chrono::steady_clock::now();
    for (size_t k = 0; k < repeats; ++k) {
        for (size_t i = start; i < start+count; ++i) {
            size_t guesses = 0;
            char out[81]{};
            checksum += TdokuSolverDpllTriadSimd(grids[i].c_str(), 2, 0, out, &guesses);
        }
    }
    double ms = std::chrono::duration<double, std::milli>(std::chrono::steady_clock::now()-begin).count();
    std::printf("%zu %zu %.9f\n", count, checksum, ms/repeats);
}
