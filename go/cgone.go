//go:build !cgo

package liannu

import "fmt"

// cgo 关闭时的明确提示（go-binding 规格）：本模块必须 CGO_ENABLED=1 构建。
func init() {
	panic(fmt.Sprint(
		"liannu-go requires cgo: build with CGO_ENABLED=1 and a C toolchain; " +
			"the liannu_c dynamic library is linked from target/release (see go/README)",
	))
}
