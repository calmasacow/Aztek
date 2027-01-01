"""Post a GitHub announcement to Discord: announce-discord.py <discussion or event JSON>.

DISCORD_WEBHOOK holds the channel's webhook URL. With --print the message goes to stdout and nothing is sent.
"""
import json
import os
import re
import sys
import time
import urllib.error
import urllib.request

# Discord refuses a longer title; the text is cut well short of its limit of 4096.
TITLE_MAX = 256
TEXT_MAX = 1500
COMMENT = re.compile(r'<!--.*?-->', re.S)
IMAGE = re.compile(r'!\[[^\]]*\]\((https://[^\s)]+)[^)]*\)|<img\b[^>]*?\bsrc="(https://[^"]+)"[^>]*>', re.I)


def is_announcement(discussion):
    # The same rule as pages.yml, so the website, the welcome screen and Discord agree.
    category = discussion['category']
    return category['slug'] == 'announcements' or category['name'].lower() == 'announcements'


def cut(text, limit):
    if len(text) <= limit:
        return text
    return text[:limit - 3].rsplit(None, 1)[0].rstrip() + '...'


def message(discussion):
    body = COMMENT.sub('', (discussion.get('body') or '').replace('\r\n', '\n'))
    image = IMAGE.search(body)
    text = re.sub(r'\n{3,}', '\n\n', IMAGE.sub('', body)).strip()
    url = discussion['html_url']
    more = f'\n\n[Read and reply on GitHub]({url})'
    embed = {
        'title': cut(discussion['title'], TITLE_MAX),
        'url': url,
        'description': (cut(text, TEXT_MAX) + more).strip(),
        'author': {'name': discussion['user']['login'], 'icon_url': discussion['user']['avatar_url']},
        'timestamp': discussion['created_at'],
    }
    if image:
        embed['image'] = {'url': image[1] or image[2]}
    return {'embeds': [embed], 'allowed_mentions': {'parse': []}}


def send(webhook, payload):
    # Discord turns away urllib's own User-Agent.
    request = urllib.request.Request(
        webhook + '?wait=true', json.dumps(payload).encode(),
        {'Content-Type': 'application/json', 'User-Agent': 'announcement-relay/1.0'})
    for attempt in range(4):
        try:
            with urllib.request.urlopen(request, timeout=30):
                return
        except urllib.error.HTTPError as error:
            # Only a rate limit is tried again: after any other answer a second try could post twice.
            if error.code != 429 or attempt == 3:
                sys.exit(f'::error::Discord answered {error.code}: {error.read().decode(errors="replace")[:500]}')
            time.sleep(min(float(error.headers.get('Retry-After') or 5), 60))
        except OSError as error:
            sys.exit(f'::error::Could not reach Discord: {error}')


def main():
    args = [arg for arg in sys.argv[1:] if arg != '--print']
    with open(args[0], encoding='utf-8') as file:
        data = json.load(file)
    discussion = data.get('discussion', data)
    if not is_announcement(discussion):
        sys.exit('::error::That discussion is not an announcement.')
    payload = message(discussion)
    if '--print' in sys.argv:
        print(json.dumps(payload, indent=2))
        return
    webhook = os.environ.get('DISCORD_WEBHOOK', '').strip()
    if not webhook:
        sys.exit('::error::The DISCORD_ANNOUNCEMENTS_WEBHOOK secret is not set.')
    send(webhook, payload)
    print(f"Posted: {discussion['title']}")


if __name__ == '__main__':
    main()
