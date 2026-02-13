# Rust Test Project

이 프로젝트는 러스트(Rust) 학습을 위한 다양한 예제 코드를 포함하고 있습니다.
기본 문법부터 비동기 처리(Tokio)까지 단계별 예제를 확인할 수 있습니다.

## 📁 프로젝트 구조

```text
src/
├── main.rs              # 메인 엔트리 포인트
└── examples/            # 학습 예제 모음
    ├── mod.rs           # 예제 통합 관리
    ├── hellow.rs        # 기초 인사말 예제
    ├── tokio_demo.rs    # Tokio 비동기 예제 (Join, WhenAll, JoinAll)
    ├── enum_match.rs    # Enum과 Match 활용 예제
    └── syntax/          # 상세 문법 예제
        ├── variables.rs
        ├── control_flow.rs
        ├── ownership.rs
        ├── structs.rs
        ├── collections.rs
        └── error_handling.rs
```

## 🚀 실행 방법

### 전체 예제 실행 (Main)
```bash
cargo run
```

### Tokio 비동기 테스트 실행 (개별 실행 권장)
비동기 예제들은 유닛 테스트로 구성되어 있어 개별적으로 실행해보기 좋습니다.

```bash
# 모든 비동기 예제 테스트
cargo test examples::tokio_demo

# 특정 예제만 실행
cargo test examples::tokio_demo::tests::test_join_all_example
```

## 📚 주요 학습 내용

- **Syntax Basics**: 변수, 소유권, 구조체, 컬렉션, 에러 처리 등
- **Enum & Pattern Matching**: 구조체 형태의 Enum과 Match 표현식 활용
- **Async Programming (Tokio)**: 
  - `tokio::spawn`을 이용한 태스크 생성
  - `tokio::join!`을 이용한 동시 대기
  - 반복문을 이용한 일괄 처리 (C# `WhenAll` 방식)
  - `futures::future::join_all`을 이용한 간결한 일괄 처리
