package liannu

import "encoding/json"

// 解码助手（Result.Decode 用；单独成文件便于阅读）。
func jsonUnmarshal(text string, v any) error {
	return json.Unmarshal([]byte(text), v)
}
