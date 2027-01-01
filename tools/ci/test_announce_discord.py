"""Unit tests for announce-discord.py. No network: the discussions are literal."""
import contextlib
import importlib.util
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest import mock

SPEC = importlib.util.spec_from_file_location('announce', Path(__file__).with_name('announce-discord.py'))
announce = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(announce)


def discussion(body='Hello.', slug='announcements', name='Announcements', title='News'):
    return {
        'title': title,
        'body': body,
        'html_url': 'https://github.com/o/r/discussions/1',
        'created_at': '2026-12-01T00:00:00Z',
        'category': {'slug': slug, 'name': name},
        'user': {'login': 'someone', 'avatar_url': 'https://example.com/a.png'},
    }


def run(data):
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder, 'discussion.json')
        path.write_text(json.dumps(data), encoding='utf-8')
        out = io.StringIO()
        with mock.patch('sys.argv', ['announce-discord.py', '--print', str(path)]), contextlib.redirect_stdout(out):
            announce.main()
        return json.loads(out.getvalue())


class Announce(unittest.TestCase):
    def test_event_and_rest_shapes_give_the_same_message(self):
        self.assertEqual(run(discussion()), run({'action': 'created', 'discussion': discussion()}))

    def test_only_announcements(self):
        self.assertTrue(announce.is_announcement(discussion(slug='announcements-1')))
        with self.assertRaises(SystemExit):
            run(discussion(slug='ideas', name='Ideas'))

    def test_cut(self):
        self.assertEqual(announce.cut('short', 10), 'short')
        self.assertEqual(announce.cut('one two three', 11), 'one...')
        embed = announce.message(discussion(body='word ' * 2000, title='t' * 400))['embeds'][0]
        self.assertLessEqual(len(embed['title']), 256)
        self.assertLessEqual(len(embed['description']), 4096)

    def test_comments_and_images(self):
        for image in ('![a](https://example.com/i.png)', '<img width="5" src="https://example.com/i.png" />'):
            embed = announce.message(discussion(body=f'Before <!-- hidden -->\n\n{image}\n\nAfter'))['embeds'][0]
            self.assertEqual(embed['image'], {'url': 'https://example.com/i.png'})
            self.assertNotIn('hidden', embed['description'])
            self.assertNotIn('i.png', embed['description'])
            self.assertIn('After', embed['description'])

    def test_nobody_is_pinged_and_an_empty_body_still_links(self):
        message = announce.message(discussion(body=None))
        self.assertEqual(message['allowed_mentions'], {'parse': []})
        self.assertTrue(message['embeds'][0]['description'].startswith('[Read and reply'))


if __name__ == '__main__':
    unittest.main()
