#include "netless/fragment.hpp"

#include <algorithm>
#include <cctype>
#include <cstring>

namespace netless {
namespace {

std::uint16_t read_u16(const std::uint8_t* data) {
    return static_cast<std::uint16_t>((data[0] << 8) | data[1]);
}

std::size_t clamp_offset(std::size_t value, std::size_t size) {
    if (size < 2) return size;
    return std::min(std::max<std::size_t>(value, 1), size - 1);
}

}  // namespace

std::optional<std::size_t> find_sni_end(const std::uint8_t* data, std::size_t size) {
    if (data == nullptr || size < 49 || data[0] != 0x16) return std::nullopt;
    const std::size_t record_end = std::min<std::size_t>(5 + read_u16(data + 3), size);
    if (data[5] != 0x01) return std::nullopt;

    std::size_t pos = 5 + 4 + 2 + 32;
    if (pos >= record_end) return std::nullopt;
    const std::size_t session_len = data[pos];
    pos += 1 + session_len;
    if (pos + 2 > record_end) return std::nullopt;
    const std::size_t ciphers_len = read_u16(data + pos);
    pos += 2 + ciphers_len;
    if (pos >= record_end) return std::nullopt;
    const std::size_t compression_len = data[pos];
    pos += 1 + compression_len;
    if (pos + 2 > record_end) return std::nullopt;
    const std::size_t extensions_len = read_u16(data + pos);
    pos += 2;
    const std::size_t extensions_end = std::min<std::size_t>(pos + extensions_len, record_end);

    while (pos + 4 <= extensions_end) {
        const std::uint16_t kind = read_u16(data + pos);
        const std::size_t len = read_u16(data + pos + 2);
        pos += 4;
        if (pos + len > extensions_end) return std::nullopt;
        if (kind == 0) {
            if (len < 5) return std::nullopt;
            std::size_t cursor = pos + 2;
            const std::size_t list_end = pos + len;
            while (cursor + 3 <= list_end) {
                const std::uint8_t name_type = data[cursor];
                const std::size_t name_len = read_u16(data + cursor + 1);
                cursor += 3;
                if (cursor + name_len > list_end) return std::nullopt;
                if (name_type == 0 && name_len > 0) return cursor + name_len;
                cursor += name_len;
            }
            return std::nullopt;
        }
        pos += len;
    }
    return std::nullopt;
}

std::optional<std::size_t> find_host_end(const std::uint8_t* data, std::size_t size) {
    if (data == nullptr) return std::nullopt;
    const char needle[] = "host:";
    constexpr std::size_t needle_len = 5;
    for (std::size_t i = 0; i + needle_len <= size; ++i) {
        bool match = true;
        for (std::size_t j = 0; j < needle_len; ++j) {
            if (std::tolower(data[i + j]) != needle[j]) {
                match = false;
                break;
            }
        }
        if (!match) continue;
        std::size_t end = i + needle_len;
        while (end < size && data[end] != '\r' && data[end] != '\n') ++end;
        return end;
    }
    return std::nullopt;
}

std::vector<Segment> split_payload(const std::uint8_t* data, std::size_t size,
                                   SplitMode mode, std::size_t fixed_offset) {
    if (size == 0) return {};
    if (mode == SplitMode::None || size < 3) return {{0, size}};

    std::size_t offset = size;
    switch (mode) {
        case SplitMode::Fixed:
            offset = fixed_offset;
            break;
        case SplitMode::SniEndPlusOne: {
            auto sni = find_sni_end(data, size);
            if (!sni) sni = find_host_end(data, size);
            offset = sni.value_or(size / 2);
            break;
        }
        case SplitMode::MidSld: {
            auto sni = find_sni_end(data, size);
            if (!sni) sni = find_host_end(data, size);
            offset = sni ? (*sni > 4 ? *sni - 4 : 1) : size / 2;
            break;
        }
        case SplitMode::None:
            return {{0, size}};
    }
    offset = clamp_offset(offset, size);
    if (offset == 0 || offset >= size) return {{0, size}};
    return {{0, offset}, {offset, size - offset}};
}

std::uint16_t internet_checksum(const std::uint8_t* data, std::size_t size) {
    std::uint32_t sum = 0;
    std::size_t i = 0;
    for (; i + 1 < size; i += 2) {
        sum += static_cast<std::uint16_t>((data[i] << 8) | data[i + 1]);
    }
    if (i < size) sum += static_cast<std::uint16_t>(data[i] << 8);
    while (sum >> 16) sum = (sum & 0xffff) + (sum >> 16);
    return static_cast<std::uint16_t>(~sum);
}

bool encode_dns_name(const std::string& name, std::vector<std::uint8_t>& out) {
    if (name.empty() || name.size() > 253) return false;
    std::vector<std::uint8_t> encoded;
    std::size_t start = 0;
    while (start <= name.size()) {
        const std::size_t dot = name.find('.', start);
        const std::size_t end = dot == std::string::npos ? name.size() : dot;
        const std::size_t len = end - start;
        if (len == 0 || len > 63) return false;
        encoded.push_back(static_cast<std::uint8_t>(len));
        encoded.insert(encoded.end(), name.begin() + static_cast<std::ptrdiff_t>(start),
                       name.begin() + static_cast<std::ptrdiff_t>(end));
        if (dot == std::string::npos) break;
        start = dot + 1;
    }
    encoded.push_back(0);
    out.insert(out.end(), encoded.begin(), encoded.end());
    return true;
}

}  // namespace netless
