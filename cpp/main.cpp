#include <algorithm>
#include <filesystem>
#include <fmt/format.h>
#include <set>
#include <stdint.h>
#include <stdio.h>
#include <sys/inotify.h>
#include <unistd.h>
#include <vector>

inline bool wait_for_file_change(const std::string& folder)
{
    int inotify_fd = inotify_init();

    if (inotify_fd == -1) {
        fmt::print("Inotify Error");
        return 0;
    }

    inotify_add_watch(inotify_fd, folder.c_str(), IN_MODIFY | IN_CREATE);

    const uint32_t inotify_event_size = sizeof(inotify_event);
    const uint32_t read_buffer_size = 1024 * (inotify_event_size + 16);

    char buffer[read_buffer_size] = { 0 };

    uint32_t length = read(inotify_fd, buffer, read_buffer_size);

    return (length > 0);
}

std::set<std::filesystem::path> get_current_files(const std::filesystem::path& path)
{
    std::set<std::filesystem::path> paths;

    for (const auto& file : std::filesystem::directory_iterator(path)) {
        paths.insert(file.path());
    }

    return paths;
}

int main()
{
    fmt::println("Hello World!");

    const std::filesystem::path serial_dir { "/dev/serial/by-id" };

    auto current_paths = get_current_files(serial_dir);

    fmt::println("Wait for change");
    wait_for_file_change("/dev/serial/by-id");

    fmt::println("Something Changed!");

    auto new_paths = get_current_files(serial_dir);

    // fmt::println("Current Paths");
    // for (const auto& file : current_paths) {
    //     fmt::println("current_path: {}", file.string());
    // }

    // fmt::println("\nNew Paths");
    // for (const auto& file : new_paths) {
    //     fmt::println("new_paths: {}", file.string());
    // }
    // fmt::println("");

    auto differences = std::vector<std::filesystem::path>();
    std::set_difference(new_paths.begin(), new_paths.end(),
        current_paths.begin(), current_paths.end(),
        std::back_inserter(differences));

    fmt::println("Differences:");
    for (const auto& elm : differences) {
        const auto& cannon = std::filesystem::canonical(elm);
        fmt::print("{}\n", cannon.string());
    }

    return 0;
}