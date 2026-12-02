// Netless native toolkit: packet-safe primitives used by the Android data path.
#pragma once

#include <cstddef>
#include <cstdint>
#include <optional>
#include <string>
#include <vector>

namespace netless {

enum class SplitMode { None, Fixed, SniEndPlusOne, MidSld };

struct Segment {
    std::size_t offset;
    std::size_t length;
};

// Find one past the end of the TLS SNI host name. Returns nullopt on any
// malformed or out-of-bounds field.
std::optional<std::size_t> find_sni_end(const std::uint8_t* data, std::size_t size);

// Find the end of an HTTP/1.x Host header value.
std::optional<std::size_t> find_host_end(const std::uint8_t* data, std::size_t size);

// Compute split points; concatenation of [offset, offset+length) equals
// [0, size). Never returns overlapping or out-of-range ranges.
std::vector<Segment> split_payload(const std::uint8_t* data, std::size_t size,
                                   SplitMode mode, std::size_t fixed_offset);

// RFC 1071 Internet checksum. Returns the value in host order.
std::uint16_t internet_checksum(const std::uint8_t* data, std::size_t size);

// Encode a DNS QNAME (without the trailing zero) into `out`.
bool encode_dns_name(const std::string& name, std::vector<std::uint8_t>& out);

}  // namespace netless
