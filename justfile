
publish:
    cargo publish --registry r404 -p anycms-config-macro
    cargo publish --registry r404 -p anycms-config

release-patch:
    cargo release patch --no-publish --execute

release-minor:
    cargo release minor --no-publish  --execute

release-major:
    cargo release major --no-publish  --execute