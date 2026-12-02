#include "netless/fragment.hpp"

#include <cassert>
#include <cstdio>
#include <cstdint>
#include <string>
#include <vector>

namespace {

std::vector<std::uint8_t> tls_hello(const std::string& host) {
    std::vector<std::uint8_t> body;
    body.push_back(0x03); body.push_back(0x03);
    body.insert(body.end(), 32, 0x11);
    body.push_back(0);
    const std::uint8_t ciphers[] = {0x00, 0x02, 0x13, 0x01};
    body.insert(body.end(), std::begin(ciphers), std::end(ciphers));
    const std::uint8_t compression[] = {0x01, 0x00};
    body.insert(body.end(), std::begin(compression), std::end(compression));

    std::vector<std::uint8_t> sni;
    const std::uint16_t list_len = static_cast<std::uint16_t>(host.size() + 3);
    sni.push_back(static_cast<std::uint8_t>(list_len >> 8));
    sni.push_back(static_cast<std::uint8_t>(list_len));
    sni.push_back(0);
    sni.push_back(static_cast<std::uint8_t>(host.size() >> 8));
    sni.push_back(static_cast<std::uint8_t>(host.size()));
    sni.insert(sni.end(), host.begin(), host.end());

    std::vector<std::uint8_t> ext = {0x00, 0x00,
                                     static_cast<std::uint8_t>(sni.size() >> 8),
                                     static_cast<std::uint8_t>(sni.size())};
    ext.insert(ext.end(), sni.begin(), sni.end());
    body.push_back(static_cast<std::uint8_t>(ext.size() >> 8));
    body.push_back(static_cast<std::uint8_t>(ext.size()));
    body.insert(body.end(), ext.begin(), ext.end());

    std::vector<std::uint8_t> hs = {0x01, 0x00, 0x00, 0x00};
    const std::uint32_t len = static_cast<std::uint32_t>(body.size());
    hs[1] = static_cast<std::uint8_t>(len >> 16);
    hs[2] = static_cast<std::uint8_t>(len >> 8);
    hs[3] = static_cast<std::uint8_t>(len);
    hs.insert(hs.end(), body.begin(), body.end());

    std::vector<std::uint8_t> record = {0x16, 0x03, 0x01,
                                        static_cast<std::uint8_t>(hs.size() >> 8),
                                        static_cast<std::uint8_t>(hs.size())};
    record.insert(record.end(), hs.begin(), hs.end());
    return record;
}

void test_reassembly() {
    const auto payload = tls_hello("example.org");
    for (auto mode : {netless::SplitMode::Fixed, netless::SplitMode::SniEndPlusOne,
                      netless::SplitMode::MidSld}) {
        auto segments = netless::split_payload(payload.data(), payload.size(), mode, 1);
        std::size_t total = 0;
        std::vector<std::uint8_t> joined;
        for (const auto& segment : segments) {
            assert(segment.offset == total);
            assert(segment.offset + segment.length <= payload.size());
            total += segment.length;
            joined.insert(joined.end(), payload.begin() + static_cast<std::ptrdiff_t>(segment.offset),
                          payload.begin() + static_cast<std::ptrdiff_t>(segment.offset + segment.length));
        }
        assert(total == payload.size());
        assert(joined == payload);
    }
}

void test_sni() {
    const auto payload = tls_hello("www.youtube.com");
    auto offset = netless::find_sni_end(payload.data(), payload.size());
    assert(offset.has_value());
    assert(*offset == payload.size());
    const std::string suffix(payload.begin() + static_cast<std::ptrdiff_t>(*offset - 15),
                             payload.end());
    assert(suffix == "www.youtube.com");

    std::uint8_t malformed[] = {0x16, 0x03, 0x01, 0x00, 0xc8};
    assert(!netless::find_sni_end(malformed, sizeof(malformed)).has_value());
}

void test_host() {
    const std::string request = "GET / HTTP/1.1\r\nHost: example.org\r\n\r\n";
    auto offset = netless::find_host_end(
        reinterpret_cast<const std::uint8_t*>(request.data()), request.size());
    assert(offset.has_value());
    assert(request.substr(*offset - 11, 11) == "example.org");
}

void test_checksum() {
    const std::uint8_t zeros[] = {0x00, 0x00};
    assert(netless::internet_checksum(zeros, sizeof(zeros)) == 0xffff);
    const std::uint8_t ones[] = {0xff, 0xff};
    assert(netless::internet_checksum(ones, sizeof(ones)) == 0x0000);
}

void test_dns_name() {
    std::vector<std::uint8_t> out;
    assert(netless::encode_dns_name("example.org", out));
    const std::vector<std::uint8_t> expected = {7, 'e', 'x', 'a', 'm', 'p', 'l', 'e',
                                                3, 'o', 'r', 'g', 0};
    assert(out == expected);
    out.clear();
    assert(!netless::encode_dns_name("a..b", out));
    assert(!netless::encode_dns_name("", out));
}

}  // namespace

int main() {
    test_reassembly();
    test_sni();
    test_host();
    test_checksum();
    test_dns_name();
    std::puts("netless native tests: ok");
    return 0;
}
